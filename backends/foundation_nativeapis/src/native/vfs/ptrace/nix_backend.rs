/// nix-based raw ptrace backend.
///
/// Uses `nix::sys::ptrace` for direct `ptrace(2)` calls.
///
/// ## ptrace semantics
///
/// The interceptor thread forks the child and runs the whole trace itself.
/// A ptrace request must come from the thread that forked (and attached to)
/// the tracee; a request from another thread fails with `ESRCH`, and the
/// tracee stays stopped. The child calls `PTRACE_TRACEME` and stops itself
/// with `SIGSTOP` before `execve`, so the tracer never races the exec:
///
/// `fork` → child `SIGSTOP` stop → `PTRACE_SETOPTIONS` → `PTRACE_SYSCALL` →
/// `PTRACE_EVENT_EXEC` → the syscall loop handles the rest.
use std::collections::{HashMap, VecDeque};
use std::ffi::CString;
use std::sync::{Arc, Mutex};

use nix::libc::{
    PTRACE_O_TRACECLONE, PTRACE_O_TRACEEXEC, PTRACE_O_TRACEEXIT, PTRACE_O_TRACEFORK,
    PTRACE_O_TRACESYSGOOD, PTRACE_O_TRACEVFORK, PTRACE_O_TRACEVFORKDONE,
};
use nix::sys::ptrace::{self, Options};
use nix::sys::signal::Signal;
use nix::sys::wait::{waitpid, WaitPidFlag, WaitStatus};
use nix::unistd::Pid;

use crate::shared::vfs::error::{VfsError, VfsResult};

use super::memory;
use super::syscall_dispatch::{self, SyscallAction, SyscallArgs};
use super::syscall_nr::{self, CLOSE};
use super::{InterceptorHandle, MountTable, SyscallInterceptor, VirtualFdTable};

/// The default number of filesystem syscalls the tracer keeps for a failure
/// report. 256 entries fit the calls around one failed redirection and hold no
/// history.
pub const DEFAULT_TRACE_ENTRIES: usize = 256;

/// A bounded trace of the filesystem syscalls that the tracer saw.
type SyscallTrace = Arc<Mutex<VecDeque<String>>>;

/// All ptrace options, set with `PTRACE_SETOPTIONS` after the child stops.
/// Includes TRACEVFORKDONE so the parent is resumed after a vfork exec/exit.
const PTRACE_OPTIONS: Options = Options::from_bits_truncate(
    PTRACE_O_TRACESYSGOOD
        | PTRACE_O_TRACEFORK
        | PTRACE_O_TRACEVFORK
        | PTRACE_O_TRACEVFORKDONE
        | PTRACE_O_TRACECLONE
        | PTRACE_O_TRACEEXEC
        | PTRACE_O_TRACEEXIT,
);

/// Wait for any child of this tracer thread, including children created with
/// `CLONE_THREAD`. `__WALL` makes `waitpid` see a clone child's stop.
/// `__WNOTHREAD` keeps each tracer on the child it forked: tests run in
/// parallel, and a plain `waitpid(-1)` would reap another test's tracee.
const WAIT_FLAGS: Option<WaitPidFlag> = Some(WaitPidFlag::__WALL.union(WaitPidFlag::__WNOTHREAD));

/// Read registers using raw `libc::ptrace` (`PTRACE_GETREGS`).
fn get_regs(pid: Pid) -> Option<libc::user_regs_struct> {
    let mut regs: libc::user_regs_struct = unsafe { std::mem::zeroed() };
    let ret = unsafe {
        libc::ptrace(
            libc::PTRACE_GETREGS,
            pid.as_raw(),
            std::ptr::null_mut::<libc::c_void>(),
            (&raw mut regs).cast::<libc::c_void>(),
        )
    };
    if ret == 0 {
        Some(regs)
    } else {
        None
    }
}

/// Report `value` as the syscall result in the tracee's return register.
///
/// The helper sets `rax` and calls `PTRACE_SETREGS`. A caller that ignores the
/// failure lets the tracee see the kernel result instead of the emulated one.
///
/// # Errors
///
/// Returns `VfsError::Backend` when `PTRACE_SETREGS` fails. The message names
/// the value and the tracee pid.
pub fn report_return_value(
    pid: Pid,
    mut regs: libc::user_regs_struct,
    value: u64,
) -> VfsResult<()> {
    regs.rax = value;
    ptrace::setregs(pid, regs).map_err(|e| VfsError::Backend {
        message: format!("ptrace setregs to report {value} failed for {pid}: {e}"),
    })?;
    Ok(())
}

/// Resume a tracee with `PTRACE_SYSCALL`.
///
/// A failed resume leaves the tracee stopped. The tracer then waits for a stop
/// that cannot happen. Return [`VfsError::Backend`] with the process
/// identifier and the errno, so the caller reports the error.
fn resume_syscall(pid: Pid, deliver: Option<Signal>) -> VfsResult<()> {
    ptrace::syscall(pid, deliver).map_err(|e| VfsError::Backend {
        message: format!("ptrace syscall resume failed for {pid}: {e}"),
    })?;
    Ok(())
}

/// nix-based raw ptrace interceptor.
pub struct NixInterceptor {
    /// The number of filesystem syscalls kept for a failure report.
    trace_entries: usize,
}

impl NixInterceptor {
    #[must_use]
    pub fn new() -> Self {
        Self {
            trace_entries: DEFAULT_TRACE_ENTRIES,
        }
    }

    /// Set how many filesystem syscalls the tracer keeps for a failure report.
    /// A value of zero becomes one.
    #[must_use]
    pub fn with_trace_entries(mut self, entries: usize) -> Self {
        self.trace_entries = entries.max(1);
        self
    }
}

impl Default for NixInterceptor {
    fn default() -> Self {
        Self::new()
    }
}

impl SyscallInterceptor for NixInterceptor {
    fn spawn(
        &self,
        mount_table: MountTable,
        command: &str,
        args: &[&str],
    ) -> VfsResult<InterceptorHandle> {
        let mount_table = Arc::new(mount_table);
        let fd_table = Arc::new(VirtualFdTable::new());
        let command = command.to_owned();
        let args: Vec<String> = args.iter().map(|arg| (*arg).to_owned()).collect();
        let trace_entries = self.trace_entries;
        let trace: SyscallTrace = Arc::new(Mutex::new(VecDeque::with_capacity(trace_entries)));

        // The thread that forks must also run every ptrace request. It sends
        // the child pid back before it starts tracing.
        let (pid_tx, pid_rx) = std::sync::mpsc::channel();
        let thread_trace = Arc::clone(&trace);
        let join_handle = std::thread::spawn(move || match fork_child(&command, &args) {
            Ok(child) => {
                let _ = pid_tx.send(Ok(child.as_raw().cast_unsigned()));
                trace_child(child, &mount_table, &fd_table, &thread_trace, trace_entries)
            }
            Err(message) => {
                let _ = pid_tx.send(Err(message.clone()));
                Err(VfsError::Backend { message }.into())
            }
        });

        let child_pid = match pid_rx.recv() {
            Ok(Ok(pid)) => pid,
            Ok(Err(message)) => return Err(VfsError::Backend { message }.into()),
            Err(_) => {
                return Err(VfsError::Backend {
                    message: "interceptor thread stopped before the child started".into(),
                }
                .into())
            }
        };

        Ok(InterceptorHandle::new(child_pid, join_handle, trace))
    }
}

/// Fork the child. The child traces itself and stops with `SIGSTOP`.
///
/// All buffers are built before the fork. Between `fork` and `execve` the
/// child calls only async-signal-safe functions, because another thread in
/// the parent may hold the allocator lock.
fn fork_child(command: &str, args: &[String]) -> Result<Pid, String> {
    let command_c =
        CString::new(command).map_err(|e| format!("invalid command {command:?}: {e}"))?;
    let mut cstrings: Vec<CString> = Vec::with_capacity(args.len() + 1);
    cstrings.push(command_c.clone());
    for arg in args {
        cstrings.push(
            CString::new(arg.as_str()).map_err(|e| format!("invalid argument {arg:?}: {e}"))?,
        );
    }
    // The argument vector must include the program name and end with a null
    // pointer.
    let mut argv_ptr: Vec<*const libc::c_char> = cstrings.iter().map(|arg| arg.as_ptr()).collect();
    argv_ptr.push(std::ptr::null());

    match unsafe { nix::unistd::fork() } {
        Ok(nix::unistd::ForkResult::Child) => unsafe {
            libc::ptrace(libc::PTRACE_TRACEME);
            libc::raise(libc::SIGSTOP);
            // `execvp` replaces the child image on success and never returns.
            libc::execvp(command_c.as_ptr(), argv_ptr.as_ptr());
            // exec failed: exit without running the parent's atexit handlers.
            libc::_exit(1)
        },
        Ok(nix::unistd::ForkResult::Parent { child }) => Ok(child),
        Err(e) => Err(format!("fork failed: {e}")),
    }
}

/// Wait for the child's first stop, then trace it until it exits.
fn trace_child(
    child: Pid,
    mount_table: &Arc<MountTable>,
    fd_table: &Arc<VirtualFdTable>,
    trace: &SyscallTrace,
    trace_entries: usize,
) -> VfsResult<i32> {
    trace_event(trace, trace_entries, "spawn");
    // The child stops with SIGSTOP after PTRACE_TRACEME and raise(SIGSTOP).
    let status = waitpid(child, WAIT_FLAGS).map_err(|e| VfsError::Backend {
        message: format!("waitpid for the first child stop failed: {e}"),
    })?;

    match status {
        WaitStatus::Exited(_, code) => return Ok(code),
        WaitStatus::Signaled(_, signal, _) => return Ok(128 + signal as i32),
        _ => {}
    }

    ptrace::setoptions(child, PTRACE_OPTIONS).map_err(|e| VfsError::Backend {
        message: format!("ptrace setoptions failed: {e}"),
    })?;
    resume_syscall(child, None)?;

    ptrace_loop(child, mount_table, fd_table, trace, trace_entries)
}

/// The `ptrace_syscall_info.op` value of a syscall-exit stop.
const PTRACE_SYSCALL_INFO_EXIT: u8 = 2;

/// The kernel's `struct ptrace_syscall_info` (Linux 5.3 and later).
///
/// `op` names the stop: 1 is an entry, 2 is an exit, 3 is a seccomp stop. The
/// union is 64 bytes, so the struct is 88 bytes.
#[repr(C)]
struct PtraceSyscallInfo {
    op: u8,
    pad: [u8; 3],
    arch: u32,
    instruction_pointer: u64,
    stack_pointer: u64,
    data: [u64; 8],
}

/// Whether this syscall stop is an exit stop.
///
/// `PTRACE_GET_SYSCALL_INFO` names the stop explicitly, so it does not depend
/// on the `orig_rax` convention. Fall back to `orig_rax == -1` when the kernel
/// cannot answer (older than 5.3).
fn is_syscall_exit(pid: Pid, regs: &libc::user_regs_struct) -> bool {
    let mut info = PtraceSyscallInfo {
        op: 0,
        pad: [0; 3],
        arch: 0,
        instruction_pointer: 0,
        stack_pointer: 0,
        data: [0; 8],
    };
    let ret = unsafe {
        libc::ptrace(
            libc::PTRACE_GET_SYSCALL_INFO,
            pid.as_raw(),
            std::mem::size_of::<PtraceSyscallInfo>() as *mut libc::c_void,
            (&raw mut info).cast::<libc::c_void>(),
        )
    };
    if ret >= 0 {
        info.op == PTRACE_SYSCALL_INFO_EXIT
    } else {
        regs.orig_rax.cast_signed() == -1
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "Keep all child stop transitions in one wait loop"
)]
fn ptrace_loop(
    child: Pid,
    mount_table: &Arc<MountTable>,
    fd_table: &Arc<VirtualFdTable>,
    trace: &SyscallTrace,
    trace_entries: usize,
) -> VfsResult<i32> {
    let mut pending_actions: HashMap<i32, (SyscallAction, i64)> = HashMap::new();

    loop {
        let status = match waitpid(Pid::from_raw(-1), WAIT_FLAGS) {
            Ok(s) => s,
            Err(nix::errno::Errno::ECHILD) => return Ok(0),
            Err(e) => {
                return Err(VfsError::Backend {
                    message: format!("waitpid failed: {e}"),
                }
                .into());
            }
        };
        match status {
            WaitStatus::Exited(pid, exit_code) => {
                trace_event(
                    trace,
                    trace_entries,
                    &format!("exit pid={pid} code={exit_code}"),
                );
                fd_table.close_all(pid.as_raw().cast_unsigned());
                pending_actions.remove(&pid.as_raw());
                if pid == child {
                    return Ok(exit_code);
                }
            }
            WaitStatus::Signaled(pid, sig, _core_dump) => {
                trace_event(
                    trace,
                    trace_entries,
                    &format!("signal-exit pid={pid} signal={sig:?}"),
                );
                fd_table.close_all(pid.as_raw().cast_unsigned());
                pending_actions.remove(&pid.as_raw());
                if pid == child {
                    return Ok(128 + sig as i32);
                }
            }
            WaitStatus::Stopped(pid, sig) => {
                // A new child from TRACEFORK/TRACEVFORK/TRACECLONE stops here
                // the first time with SIGSTOP. Consume that stop and let the
                // child run. Any other signal is delivered to the tracee.
                let deliver = if sig == Signal::SIGSTOP {
                    None
                } else {
                    Some(sig)
                };
                trace_event(
                    trace,
                    trace_entries,
                    &format!("stop pid={pid} signal={sig:?}"),
                );
                resume_syscall(pid, deliver)?;
            }
            WaitStatus::PtraceSyscall(pid) => {
                // Syscall stop — dispatch using raw getregs.
                if let Some(regs) = get_regs(pid) {
                    // The kernel sets `orig_rax` to -1 at a syscall-exit stop
                    // and to the syscall number at an entry stop. Classify by
                    // that value, not by the pending map: a fork child can
                    // stop first at the fork's exit, which would insert a
                    // spurious pending action and swap every later pair.
                    let is_exit = is_syscall_exit(pid, &regs);

                    if is_exit {
                        if let Some((action, _syscall_nr)) = pending_actions.remove(&pid.as_raw()) {
                            match action {
                                SyscallAction::Passthrough => {}
                                SyscallAction::Skip { return_value } => {
                                    report_return_value(pid, regs, return_value.cast_unsigned())?;
                                }
                                SyscallAction::SkipError { errno } => {
                                    report_return_value(pid, regs, (-errno).cast_unsigned())?;
                                }
                                SyscallAction::CloseThenSkip { return_value, .. } => {
                                    // The replaced `close` has run. Report the
                                    // result of the original syscall.
                                    report_return_value(pid, regs, return_value.cast_unsigned())?;
                                }
                            }
                        }
                        resume_syscall(pid, None)?;
                    } else {
                        let syscall_args = SyscallArgs {
                            nr: regs.orig_rax.cast_signed(),
                            arg0: regs.rdi,
                            arg1: regs.rsi,
                            arg2: regs.rdx,
                            arg3: regs.r10,
                            arg4: regs.r8,
                            arg5: regs.r9,
                        };

                        let action = syscall_dispatch::on_syscall_entry(
                            pid,
                            &syscall_args,
                            mount_table,
                            fd_table,
                        );
                        record_syscall(trace, trace_entries, pid, &syscall_args, &action);

                        // `CloseThenSkip` replaces the syscall with
                        // `close(fd)`. The entry stop is where the kernel has
                        // not run the call yet, so `orig_rax` and `rdi` decide
                        // what it runs.
                        if let SyscallAction::CloseThenSkip { fd, .. } = &action {
                            let mut rewritten = regs;
                            rewritten.orig_rax = CLOSE as u64;
                            rewritten.rdi = *fd;
                            ptrace::setregs(pid, rewritten).map_err(|e| VfsError::Backend {
                                message: format!(
                                    "ptrace setregs to run close({fd}) in place of the syscall failed for {pid}: {e}"
                                ),
                            })?;
                        }

                        pending_actions.insert(pid.as_raw(), (action, syscall_args.nr));
                        resume_syscall(pid, None)?;
                    }
                } else {
                    // The tracer cannot read the registers, so it cannot
                    // dispatch the syscall. Report it; do not leave the
                    // tracee stopped.
                    return Err(VfsError::Backend {
                        message: format!(
                            "PTRACE_GETREGS failed for {pid}: {}",
                            nix::errno::Errno::last()
                        ),
                    }
                    .into());
                }
            }
            WaitStatus::PtraceEvent(pid, _sig, event) => {
                match event {
                    libc::PTRACE_EVENT_FORK
                    | libc::PTRACE_EVENT_VFORK
                    | libc::PTRACE_EVENT_CLONE => {
                        let new_pid_raw = ptrace::getevent(pid).map_err(|e| VfsError::Backend {
                            message: format!("ptrace getevent failed for {pid}: {e}"),
                        })?;
                        let new_pid = Pid::from_raw(i32::try_from(new_pid_raw).map_err(|_| VfsError::Backend {
                            message: format!("Child process identifier {new_pid_raw} exceeds the Linux range"),
                        })?);
                        trace_event(
                            trace,
                            trace_entries,
                            &format!("fork pid={pid} child={new_pid}"),
                        );
                        fd_table.clone_for_child(
                            pid.as_raw().cast_unsigned(),
                            new_pid.as_raw().cast_unsigned(),
                        );
                        // Do not resume the new child here. Its own first
                        // stop arrives in this loop and is consumed there.
                        resume_syscall(pid, None)?;
                    }
                    libc::PTRACE_EVENT_VFORK_DONE => {
                        // The child has completed exec/exit and the parent is
                        // unblocked. Resume the parent with syscall tracing.
                        resume_syscall(pid, None)?;
                    }
                    libc::PTRACE_EVENT_EXEC => {
                        trace_event(trace, trace_entries, &format!("exec pid={pid}"));
                        fd_table.close_cloexec(pid.as_raw().cast_unsigned());
                        resume_syscall(pid, None)?;
                    }
                    _ => {
                        resume_syscall(pid, None)?;
                    }
                }
            }
            _ => {}
        }
    }
}

/// Append one event to the bounded trace.
fn trace_event(trace: &SyscallTrace, capacity: usize, line: &str) {
    if let Ok(mut trace) = trace.lock() {
        if trace.len() >= capacity {
            trace.pop_front();
        }
        trace.push_back(line.to_string());
    }
}

/// Append one filesystem syscall and the action it got to the bounded trace.
fn record_syscall(
    trace: &SyscallTrace,
    capacity: usize,
    pid: Pid,
    args: &SyscallArgs,
    action: &SyscallAction,
) {
    let Some(name) = syscall_nr::name(args.nr) else {
        return;
    };
    let detail = match syscall_path(pid, args) {
        Some(Ok(path)) => path,
        // Name the exact read failure: a fork child on a non-root host can
        // deny both process_vm_readv and PTRACE_PEEKDATA (issue #1393).
        Some(Err(error)) => format!("path read failed: {error}"),
        None => format!("fd={} a1={:#x} a2={}", args.arg0, args.arg1, args.arg2),
    };
    trace_event(
        trace,
        capacity,
        &format!(
            "pid={} {name}({detail}) -> {}",
            pid.as_raw(),
            action_summary(action)
        ),
    );
}

/// The path argument of a path syscall, when the tracee's memory holds it.
fn syscall_path(pid: Pid, args: &SyscallArgs) -> Option<VfsResult<String>> {
    let address = match args.nr {
        syscall_nr::OPEN
        | syscall_nr::STAT
        | syscall_nr::LSTAT
        | syscall_nr::ACCESS
        | syscall_nr::UNLINK
        | syscall_nr::MKDIR
        | syscall_nr::RMDIR
        | syscall_nr::CREAT
        | syscall_nr::CHMOD
        | syscall_nr::TRUNCATE
        | syscall_nr::RENAME
        | syscall_nr::SYMLINK
        | syscall_nr::READLINK => args.arg0,
        syscall_nr::OPENAT
        | syscall_nr::MKDIRAT
        | syscall_nr::FCHMODAT
        | syscall_nr::FACCESSAT
        | syscall_nr::NEWFSTATAT
        | syscall_nr::UNLINKAT
        | syscall_nr::RENAMEAT
        | syscall_nr::RENAMEAT2
        | syscall_nr::READLINKAT
        | syscall_nr::SYMLINKAT
        | syscall_nr::OPENAT2
        | syscall_nr::FACCESSAT2
        | syscall_nr::STATX => args.arg1,
        _ => return None,
    };
    Some(memory::read_tracee_string(pid, address, 256))
}

/// A short form of the action, for the trace.
fn action_summary(action: &SyscallAction) -> String {
    match action {
        SyscallAction::Passthrough => "passthrough".to_string(),
        SyscallAction::Skip { return_value } => format!("skip({return_value})"),
        SyscallAction::SkipError { errno } => format!("error({errno})"),
        SyscallAction::CloseThenSkip { fd, return_value } => {
            format!("close({fd})->{return_value}")
        }
    }
}
