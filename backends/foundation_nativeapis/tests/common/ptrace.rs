/// Probe whether this kernel can trace a child and read its registers.
///
/// WHY: an emulated amd64 kernel returns `EIO` from
/// `PTRACE_GETREGS` for every traced process. A native amd64 Linux kernel
/// returns the registers. The caller must know which kernel it runs on before
/// it reports a tracer failure.
///
/// WHAT: fork. The child calls `PTRACE_TRACEME` and stops itself with
/// `SIGSTOP`. The parent waits, then calls `PTRACE_GETREGS`, and always
/// resumes and reaps the child.
///
/// HOW: the result is `Ok(())` when the registers are readable, and `Err(errno)`
/// otherwise. `EIO` means an emulated kernel, `EPERM` a seccomp or `Yama`
/// policy, and `ESRCH` that the tracee is gone.
#[cfg(target_os = "linux")]
pub fn ptrace_available() -> Result<(), i32> {
    use std::ptr;

    #[inline]
    fn last_errno() -> i32 {
        std::io::Error::last_os_error()
            .raw_os_error()
            .unwrap_or(libc::EIO)
    }

    // SAFETY: `fork` duplicates the process. The child calls only
    // async-signal-safe libc functions before `_exit`, as the POSIX rules for
    // the window between `fork` and `exec` require.
    let child = unsafe { libc::fork() };
    if child < 0 {
        return Err(last_errno());
    }
    if child == 0 {
        // Child: ask the kernel to make the parent the tracer, then stop so the
        // parent can read the registers. If `PTRACE_TRACEME` fails, exit at
        // once: an untraced `SIGSTOP` would block the parent forever.
        let traced = unsafe {
            libc::ptrace(
                libc::PTRACE_TRACEME,
                0 as libc::pid_t,
                ptr::null_mut::<libc::c_void>(),
                ptr::null_mut::<libc::c_void>(),
            )
        };
        if traced == -1 {
            unsafe { libc::_exit(1) };
        }
        unsafe { libc::raise(libc::SIGSTOP) };
        unsafe { libc::_exit(0) };
    }

    let mut status = 0;
    // A traced child's stop is reported without `WUNTRACED`.
    let waited = unsafe { libc::waitpid(child, &raw mut status, 0) };
    if waited < 0 {
        let errno = last_errno();
        unsafe {
            libc::kill(child, libc::SIGKILL);
            libc::waitpid(child, &raw mut status, 0);
        }
        return Err(errno);
    }
    if libc::WIFEXITED(status) || libc::WIFSIGNALED(status) {
        // `PTRACE_TRACEME` failed in the child, so the tracee is gone.
        return Err(libc::ESRCH);
    }
    if !libc::WIFSTOPPED(status) {
        unsafe {
            libc::kill(child, libc::SIGKILL);
            libc::waitpid(child, &raw mut status, 0);
        }
        return Err(libc::EIO);
    }

    let mut regs: libc::user_regs_struct = unsafe { std::mem::zeroed() };
    let read = unsafe {
        libc::ptrace(
            libc::PTRACE_GETREGS,
            child,
            ptr::null_mut::<libc::c_void>(),
            ptr::from_mut(&mut regs).cast::<libc::c_void>(),
        )
    };
    let result = if read == -1 {
        Err(last_errno())
    } else {
        Ok(())
    };

    // Resume the stopped tracee (detach with signal 0) and reap it. If detach
    // fails, kill it, so this never leaves a stopped process or a zombie.
    let detached = unsafe {
        libc::ptrace(
            libc::PTRACE_DETACH,
            child,
            ptr::null_mut::<libc::c_void>(),
            ptr::null_mut::<libc::c_void>(),
        )
    };
    if detached == -1 {
        unsafe { libc::kill(child, libc::SIGKILL) };
    }
    unsafe { libc::waitpid(child, &raw mut status, 0) };
    result
}
