//! The privileged Linux process boundary for a linked Firecracker jail.

use std::{
    ffi::{CString, OsString},
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    net::Shutdown,
    os::{
        fd::{AsRawFd, FromRawFd, OwnedFd},
        unix::{
            ffi::OsStrExt as _,
            fs::{DirBuilderExt as _, MetadataExt as _, OpenOptionsExt as _, PermissionsExt as _},
            net::UnixStream,
        },
    },
    path::{Component, Path, PathBuf},
    process::{Child, Command, ExitStatus, Stdio},
    sync::Arc,
    time::Duration,
};

use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};

use crate::shared::{
    error::{SandboxError, SandboxResult},
    host::{ChildProcess, ProcessExit},
    ids::SandboxId,
    BoxFuture,
};

pub(crate) const SUPERVISOR_ROLE: &str = "fc_jail";
pub(crate) const CONTROL_DESCRIPTOR: libc::c_int = 5;
const JAIL_BINARY: &str = "ewe_sandbox";
pub(super) fn digest() -> &'static str {
    #[cfg(target_arch = "x86_64")]
    return env!("FOUNDATION_SANDBOX_FIRECRACKER_X86_64_JAILER_SHA256");
    #[cfg(target_arch = "aarch64")]
    return env!("FOUNDATION_SANDBOX_FIRECRACKER_AARCH64_JAILER_SHA256");
    #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
    return "";
}

const PID_FILE: &str = "ewe_sandbox.pid";

/// Host isolation settings provided by the administrator.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub(crate) struct Policy {
    root: PathBuf,
    cgroup: PathBuf,
    first_identity: u32,
    identities: u32,
    memory_overhead_mib: u64,
    tasks: u32,
}

impl Policy {
    pub(crate) fn discover(lookup: impl Fn(&str) -> Option<OsString>) -> io::Result<Self> {
        if !cfg!(target_feature = "crt-static") {
            return Err(invalid(
                "linked jailer requires a statically linked operator",
            ));
        }
        let value = |name: &str| {
            lookup(name).ok_or_else(|| invalid(format!("missing {name} for the linked jailer")))
        };
        let number = |name| {
            value(name)?
                .to_str()
                .and_then(|text| text.parse::<u32>().ok())
                .filter(|value| *value > 0)
                .ok_or_else(|| invalid(format!("invalid {name} for the linked jailer")))
        };
        let policy = Self {
            root: value("EWE_SANDBOX_JAIL_ROOT")?.into(),
            cgroup: value("EWE_SANDBOX_JAIL_CGROUP")?.into(),
            first_identity: number("EWE_SANDBOX_JAIL_FIRST_ID")?,
            identities: number("EWE_SANDBOX_JAIL_ID_COUNT")?,
            memory_overhead_mib: u64::from(number("EWE_SANDBOX_JAIL_MEMORY_OVERHEAD_MIB")?),
            tasks: number("EWE_SANDBOX_JAIL_TASKS_MAX")?,
        };
        policy.validate_shape()?;
        Ok(policy)
    }

    /// Check host permissions and mount options without creating a jail.
    pub(crate) fn check_host(&self) -> io::Result<()> {
        authorized_account()?;
        self.validate_shape()?;
        protected_root(&self.root)?;
        check_device_mount(&self.root)?;
        protected_root(&Path::new("/sys/fs/cgroup").join(&self.cgroup))
    }

    fn validate_shape(&self) -> io::Result<()> {
        if !self.root.is_absolute()
            || self.cgroup.as_os_str().is_empty()
            || self
                .cgroup
                .components()
                .any(|part| !matches!(part, Component::Normal(_)))
            || self.first_identity == 0
            || self.identities == 0
            || self.first_identity.checked_add(self.identities).is_none()
            || self.tasks == 0
        {
            return Err(invalid("invalid linked jailer isolation settings"));
        }
        Ok(())
    }

    pub(super) fn root_for(&self, id: &SandboxId) -> PathBuf {
        self.root.join(JAIL_BINARY).join(id.as_str()).join("root")
    }
}

/// The inode of a newly allocated private build disk.
#[cfg(feature = "images")]
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub(crate) struct BuildSnapshot {
    device: u64,
    inode: u64,
    group: u32,
}

#[cfg(feature = "images")]
impl BuildSnapshot {
    pub(crate) fn new(metadata: &fs::Metadata) -> io::Result<Self> {
        if !metadata.is_file()
            || metadata.uid() != 0
            || metadata.mode() & 0o7777 != 0o600
            || metadata.nlink() != 1
        {
            return Err(invalid(
                "a jail build disk must be a private host-owned file",
            ));
        }
        Ok(Self {
            device: metadata.dev(),
            inode: metadata.ino(),
            group: metadata.gid(),
        })
    }

    pub(crate) fn verify_restored(self, metadata: &fs::Metadata) -> io::Result<()> {
        if Self::new(metadata)? != self {
            return Err(invalid("the private disk changed"));
        }
        Ok(())
    }

    fn lease(self, source: &Path, identity: u32) -> io::Result<File> {
        if identity == 0 || identity == u32::MAX {
            return Err(invalid("invalid private disk lease identity"));
        }
        let disk = OpenOptions::new()
            .read(true)
            .write(true)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
            .open(source)?;
        self.verify_restored(&disk.metadata()?)?;
        std::os::unix::fs::fchown(&disk, Some(identity), None)?;
        Ok(disk)
    }
}

#[derive(Deserialize, Serialize)]
pub(super) struct Launch {
    pub id: SandboxId,
    pub policy: Policy,
    pub jailer: PathBuf,
    pub jailer_sha256: String,
    pub kernel: PathBuf,
    pub initramfs: PathBuf,
    pub disk: PathBuf,
    pub writable: bool,
    #[cfg(feature = "images")]
    pub build_snapshot: Option<BuildSnapshot>,
    pub console: PathBuf,
    pub tap: Option<String>,
    pub memory_mib: u32,
    pub vcpus: u8,
}

pub(crate) fn policy(
    ctx: &foundation_context::Ctx,
    launch: crate::shared::spec::FirecrackerLaunch,
) -> SandboxResult<Option<Policy>> {
    use crate::shared::spec::FirecrackerLaunch;
    let denied = |reason: String| SandboxError::InvalidSpec {
        field: "firecracker_launch".to_string(),
        reason,
    };
    let linked = ctx.get::<super::linked::LinkedRuntime>();
    match (launch, linked) {
        (FirecrackerLaunch::HostDefault, None) => Ok(None),
        (FirecrackerLaunch::HostDefault, Some(linked)) => {
            Ok(Some(linked.jailer.clone().map_err(denied)?))
        }
        (FirecrackerLaunch::Unjailed, Some(linked)) if linked.allow_unjailed => Ok(None),
        (FirecrackerLaunch::Unjailed, _) => {
            Err(denied("this host does not permit unjailed linked Firecracker".to_string()).into())
        }
    }
}

fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message.into())
}

fn protected_root(path: &Path) -> io::Result<()> {
    for ancestor in path.ancestors() {
        let metadata = fs::symlink_metadata(ancestor)?;
        if !metadata.is_dir() || metadata.uid() != 0 || metadata.mode() & 0o022 != 0 {
            return Err(invalid(format!(
                "linked jail path is not protected: {}",
                ancestor.display()
            )));
        }
    }
    Ok(())
}

fn path_c_string(path: &Path) -> io::Result<CString> {
    CString::new(path.as_os_str().as_bytes()).map_err(io::Error::other)
}

fn syscall_ok(result: libc::c_int) -> io::Result<()> {
    if result == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

fn check_device_mount(path: &Path) -> io::Result<()> {
    let path = path_c_string(path)?;
    let mut info = std::mem::MaybeUninit::<libc::statvfs>::uninit();
    // SAFETY: The system call writes to the supplied stat buffer.
    syscall_ok(unsafe { libc::statvfs(path.as_ptr(), info.as_mut_ptr()) })?;
    // SAFETY: A successful call initialized the buffer.
    if unsafe { info.assume_init() }.f_flag & libc::ST_NODEV != 0 {
        return Err(invalid("linked jail root is on a nodev mount"));
    }
    Ok(())
}

fn private_mounts() -> io::Result<()> {
    // SAFETY: This is a separate supervisor process and changes only its mount namespace.
    syscall_ok(unsafe { libc::unshare(libc::CLONE_NEWNS) })?;
    // SAFETY: The system call makes propagation private inside the new namespace.
    syscall_ok(unsafe {
        libc::mount(
            std::ptr::null(),
            c"/".as_ptr(),
            std::ptr::null(),
            libc::MS_REC | libc::MS_PRIVATE,
            std::ptr::null(),
        )
    })
}

fn restrict_file(path: &Path, mode: u32) -> io::Result<File> {
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(mode)
        .open(path)?;
    // The jail identity must be able to read staged inputs under a restrictive umask.
    file.set_permissions(std::fs::Permissions::from_mode(mode))?;
    Ok(file)
}

fn stage_executable(source: &Path, destination: &Path, digest: Option<&str>) -> io::Result<()> {
    let mut source = File::open(source)?;
    let mut copy = restrict_file(destination, 0o500)?;
    io::copy(&mut source, &mut copy)?;
    drop(copy);
    if let Some(expected) = digest {
        let mut input = File::open(destination)?;
        let mut hasher = Sha256::new();
        io::copy(&mut input, &mut hasher)?;
        if format!("{:x}", hasher.finalize()) != expected {
            return Err(invalid(
                "the staged Firecracker jailer has an unexpected checksum",
            ));
        }
    }
    Ok(())
}

fn stage_disk(owner: &File, target: &Path, writable: bool, identity: u32) -> io::Result<()> {
    let metadata = owner.metadata()?;
    if !metadata.is_file() {
        return Err(invalid("jailed Firecracker disk must be a regular file"));
    }
    if !writable && metadata.mode() & 0o004 == 0 {
        let mut owner = owner;
        let mut copy = restrict_file(target, 0o444)?;
        io::copy(&mut owner, &mut copy)?;
        return Ok(());
    }
    if writable && (metadata.uid() != identity || metadata.mode() & 0o600 != 0o600) {
        return Err(invalid(
            "writable Firecracker disk requires read and write access for its reserved jail identity",
        ));
    }
    restrict_file(target, 0o600)?;
    let source =
        CString::new(format!("/proc/self/fd/{}", owner.as_raw_fd())).map_err(io::Error::other)?;
    let target = path_c_string(target)?;
    // SAFETY: The bind mount uses an owned regular file and a new target in the private root.
    syscall_ok(unsafe {
        libc::mount(
            source.as_ptr(),
            target.as_ptr(),
            std::ptr::null(),
            libc::MS_BIND,
            std::ptr::null(),
        )
    })?;
    if !writable {
        // SAFETY: The target is the preceding bind mount in this mount namespace.
        syscall_ok(unsafe {
            libc::mount(
                std::ptr::null(),
                target.as_ptr(),
                std::ptr::null(),
                libc::MS_BIND
                    | libc::MS_REMOUNT
                    | libc::MS_RDONLY
                    | libc::MS_NODEV
                    | libc::MS_NOSUID,
                std::ptr::null(),
            )
        })?;
    }
    Ok(())
}

fn copy_input(source: &Path, target: &Path) -> io::Result<()> {
    let mut source = File::open(source)?;
    if !source.metadata()?.is_file() {
        return Err(invalid("jailed Firecracker input must be a regular file"));
    }
    io::copy(&mut source, &mut restrict_file(target, 0o444)?)?;
    Ok(())
}

fn pidfd(pid: u32) -> io::Result<OwnedFd> {
    // SAFETY: pidfd_open takes a process identifier and returns a new descriptor.
    let fd = unsafe { libc::syscall(libc::SYS_pidfd_open, pid, 0) };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    let fd = libc::c_int::try_from(fd).map_err(io::Error::other)?;
    // SAFETY: A successful pidfd_open creates a descriptor owned by the caller.
    Ok(unsafe { OwnedFd::from_raw_fd(fd) })
}

fn poll(control: &UnixStream, monitor: Option<&OwnedFd>, millis: i32) -> io::Result<(bool, bool)> {
    let mut descriptors = [
        libc::pollfd {
            fd: control.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        },
        libc::pollfd {
            fd: monitor.map_or(-1, AsRawFd::as_raw_fd),
            events: libc::POLLIN,
            revents: 0,
        },
    ];
    loop {
        // SAFETY: The descriptors array is writable for the duration of poll.
        let result = unsafe { libc::poll(descriptors.as_mut_ptr(), 2, millis) };
        if result >= 0 {
            return Ok((descriptors[0].revents != 0, descriptors[1].revents != 0));
        }
        let error = io::Error::last_os_error();
        if error.kind() != io::ErrorKind::Interrupted {
            return Err(error);
        }
    }
}

fn wait_launch(process: &mut Child, control: &UnixStream) -> io::Result<ExitStatus> {
    loop {
        if let Some(status) = process.try_wait()? {
            return Ok(status);
        }
        if poll(control, None, 20)?.0 {
            process.kill()?;
            return process.wait();
        }
    }
}

fn monitor_pid(root: &Path, cgroup: &Path, identity: u32) -> io::Result<(u32, OwnedFd)> {
    let pid = fs::read_to_string(root.join(PID_FILE))?
        .trim()
        .parse::<u32>()
        .map_err(io::Error::other)?;
    if pid < 2 {
        return Err(invalid("invalid jailed monitor process identifier"));
    }
    let fd = pidfd(pid)?;
    let processes = fs::read_to_string(cgroup.join("cgroup.procs"))?;
    if !processes
        .lines()
        .any(|value| value.parse::<u32>() == Ok(pid))
    {
        return Err(invalid(
            "Firecracker monitor is outside the assigned control group",
        ));
    }
    let status = fs::read_to_string(format!("/proc/{pid}/status"))?;
    for prefix in ["Uid:", "Gid:"] {
        let ids = status.lines().find_map(|line| line.strip_prefix(prefix));
        if identity == 0
            || !ids.is_some_and(|ids| {
                let mut ids = ids.split_whitespace();
                (0..4).all(|_| ids.next().and_then(|id| id.parse().ok()) == Some(identity))
                    && ids.next().is_none()
            })
        {
            return Err(invalid(
                "Firecracker monitor does not use the reserved identity",
            ));
        }
    }
    Ok((pid, fd))
}

fn reaper() -> io::Result<()> {
    // SAFETY: This supervisor adopts only its descendants when the jailer parent exits.
    syscall_ok(unsafe { libc::prctl(libc::PR_SET_CHILD_SUBREAPER, 1, 0, 0, 0) })
}

fn reap(pid: u32) -> io::Result<i32> {
    let pid = libc::pid_t::try_from(pid).map_err(io::Error::other)?;
    let mut status = 0;
    loop {
        // SAFETY: The child has exited and waitpid writes to the status storage.
        if unsafe { libc::waitpid(pid, &raw mut status, 0) } == pid {
            return Ok(if libc::WIFEXITED(status) {
                libc::WEXITSTATUS(status)
            } else {
                128 + libc::WTERMSIG(status)
            });
        }
        let error = io::Error::last_os_error();
        if error.kind() != io::ErrorKind::Interrupted {
            return Err(error);
        }
    }
}

fn supervise(
    launch: &Launch,
    control: &mut UnixStream,
    root: &Path,
    cgroup: &Path,
    identity: u32,
    disk: &File,
    ready: &mut bool,
) -> io::Result<i32> {
    if let Some(tap) = &launch.tap {
        crate::native::firecracker_network::jail_tap_owner(tap, identity)?;
    }
    let staging = root.with_file_name("stage");
    let stage_binary = staging.join(JAIL_BINARY);
    let stage_jailer = staging.join("jailer");
    stage_executable(Path::new("/proc/self/exe"), &stage_binary, None)?;
    stage_executable(&launch.jailer, &stage_jailer, Some(&launch.jailer_sha256))?;
    copy_input(&launch.kernel, &root.join("vmlinux"))?;
    copy_input(&launch.initramfs, &root.join("initramfs"))?;
    stage_disk(disk, &root.join("rootfs"), launch.writable, identity)?;
    let memory = (u64::from(launch.memory_mib) + launch.policy.memory_overhead_mib)
        .checked_mul(1_048_576)
        .ok_or_else(|| invalid("linked jail memory limit is too large"))?;
    let log = OpenOptions::new()
        .append(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(&launch.console)?;
    let limit = u32::from(launch.vcpus) * 100_000;
    let process = Command::new(&stage_jailer)
        .arg("--exec-file")
        .arg(stage_binary)
        .arg("--id")
        .arg(launch.id.as_str())
        .arg("--uid")
        .arg(identity.to_string())
        .arg("--gid")
        .arg(identity.to_string())
        .arg("--chroot-base-dir")
        .arg(&launch.policy.root)
        .args(["--new-pid-ns", "--cgroup-version", "2", "--parent-cgroup"])
        .arg(&launch.policy.cgroup)
        .arg("--cgroup")
        .arg(format!("memory.max={memory}"))
        .arg("--cgroup")
        .arg(format!("pids.max={}", launch.policy.tasks))
        .arg("--cgroup")
        .arg(format!("cpu.max={limit} 100000"))
        .args(["--", "firecracker"])
        .env_clear()
        .stdin(Stdio::null())
        .stdout(log.try_clone()?)
        .stderr(log)
        .spawn()?;
    let mut process = process;
    let status = match wait_launch(&mut process, control) {
        Ok(status) => status,
        Err(error) => {
            let _ = process.kill();
            let _ = process.wait();
            return Err(error);
        }
    };
    if !status.success() {
        return Err(invalid(format!(
            "upstream Firecracker jailer exited with {status}"
        )));
    }
    let (pid, monitor) = monitor_pid(root, cgroup, identity)?;
    *ready = control.write_all(&pid.to_ne_bytes()).is_ok();
    if !*ready || poll(control, Some(&monitor), -1)?.0 {
        fs::write(cgroup.join("cgroup.kill"), b"1")?;
    }
    reap(pid)
}

fn open_disk(launch: &Launch, identity: u32) -> io::Result<File> {
    #[cfg(not(feature = "images"))]
    let _ = identity;
    #[cfg(feature = "images")]
    if let Some(snapshot) = launch.build_snapshot {
        if !launch.writable {
            return Err(invalid("a jail build disk must be writable"));
        }
        return snapshot.lease(&launch.disk, identity);
    }
    OpenOptions::new()
        .read(true)
        .write(launch.writable)
        .open(&launch.disk)
}

fn stop_group(cgroup: &Path) -> io::Result<()> {
    fs::write(cgroup.join("cgroup.kill"), b"1")?;
    loop {
        // SAFETY: Wait only for descendants adopted by the per-guest supervisor.
        if unsafe { libc::waitpid(-1, std::ptr::null_mut(), 0) } > 0 {
            continue;
        }
        let error = io::Error::last_os_error();
        match error.raw_os_error() {
            Some(libc::ECHILD) => break,
            Some(libc::EINTR) => {}
            _ => return Err(error),
        }
    }
    fs::remove_dir(cgroup)
}

fn authorized_account() -> io::Result<()> {
    // SAFETY: This call only reads the effective user identifier.
    if unsafe { libc::geteuid() } != 0 {
        return Err(invalid(
            "linked Firecracker jailer requires the authorized host account",
        ));
    }
    Ok(())
}

fn supervisor_channel() -> io::Result<UnixStream> {
    authorized_account()?;
    // SAFETY: This only checks the inherited descriptor number.
    if unsafe { libc::fcntl(CONTROL_DESCRIPTOR, libc::F_GETFD) } < 0 {
        return Err(invalid("missing linked jail controller channel"));
    }
    // SAFETY: This role owns the dedicated controller socket inherited at exec.
    Ok(unsafe { UnixStream::from_raw_fd(CONTROL_DESCRIPTOR) })
}

#[allow(
    clippy::too_many_lines,
    reason = "the supervisor keeps setup and process cleanup in one ordered scope"
)]
pub(crate) fn run_supervisor() -> i32 {
    let mut control = match supervisor_channel() {
        Ok(control) => control,
        Err(error) => {
            eprintln!("ewe_sandbox: Firecracker jailer: {error}");
            return 125;
        }
    };
    let mut ready = false;
    let result = (|| {
        let mut size = [0u8; 4];
        control.read_exact(&mut size)?;
        let size = u32::from_ne_bytes(size) as usize;
        let limits = crate::shared::limits::SandboxLimits::default();
        if size > limits.max_message_bytes {
            return Err(invalid("linked jail launch is too large"));
        }
        let mut bytes = vec![0u8; size];
        control.read_exact(&mut bytes)?;
        let launch: Launch = serde_json::from_slice(&bytes)?;
        launch.policy.validate_shape()?;
        protected_root(&launch.policy.root)?;
        check_device_mount(&launch.policy.root)?;
        private_mounts()?;
        reaper()?;
        let cgroup_parent = Path::new("/sys/fs/cgroup").join(&launch.policy.cgroup);
        protected_root(&cgroup_parent)?;
        let cgroup = cgroup_parent.join(launch.id.as_str());
        let parent = launch.policy.root.join(JAIL_BINARY);
        fs::create_dir_all(&parent)?;
        let owned = parent.join(launch.id.as_str());
        fs::DirBuilder::new().mode(0o700).create(&owned)?;
        let root = launch.policy.root_for(&launch.id);
        let staging = owned.join("stage");
        let ids = launch.policy.root.join("identities");
        let result = (|| {
            fs::create_dir_all(&ids)?;
            for identity in launch.policy.first_identity
                ..launch.policy.first_identity + launch.policy.identities
            {
                let lease = ids.join(identity.to_string());
                match fs::create_dir(&lease) {
                    Ok(()) => {
                        let mut reusable = true;
                        let result = (|| {
                            fs::create_dir(&root)?;
                            fs::create_dir(&staging)?;
                            fs::create_dir(&cgroup)?;
                            let disk = open_disk(&launch, identity);
                            let result = match &disk {
                                Ok(disk) => supervise(
                                    &launch,
                                    &mut control,
                                    &root,
                                    &cgroup,
                                    identity,
                                    disk,
                                    &mut ready,
                                ),
                                Err(error) => Err(io::Error::new(error.kind(), error.to_string())),
                            };
                            reusable = false;
                            stop_group(&cgroup)?;
                            #[cfg(feature = "images")]
                            if let (Some(snapshot), Ok(disk)) = (launch.build_snapshot, disk) {
                                std::os::unix::fs::fchown(&disk, Some(0), Some(snapshot.group))?;
                                disk.set_permissions(fs::Permissions::from_mode(0o600))?;
                                snapshot.verify_restored(&disk.metadata()?)?;
                            }
                            reusable = true;
                            result
                        })();
                        if reusable {
                            let remove_lease = fs::remove_dir(&lease);
                            return result.and_then(|status| remove_lease.map(|()| status));
                        }
                        return result;
                    }
                    Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                    Err(error) => return Err(error),
                }
            }
            Err(invalid("no linked jail identities are available"))
        })();
        // Dropping the mount namespace after this role exits also removes any bind mount.
        let unmount = fs::symlink_metadata(root.join("rootfs")).map(|_| ());
        if unmount.is_ok() {
            let disk = path_c_string(&root.join("rootfs"))?;
            // SAFETY: This detaches only the staged drive mount in the private namespace.
            unsafe { libc::umount2(disk.as_ptr(), libc::MNT_DETACH) };
        }
        let cleanup = fs::remove_dir_all(owned);
        result.and_then(|status| cleanup.map(|()| status))
    })();
    match result {
        Ok(status) => status,
        Err(error) => {
            if !ready {
                let _ = write_start_error(&mut control, &error);
            }
            eprintln!("ewe_sandbox: Firecracker jailer: {error}");
            125
        }
    }
}

fn write_start_error(control: &mut UnixStream, error: &io::Error) -> io::Result<()> {
    let message = error.to_string();
    let limit = crate::shared::limits::SandboxLimits::default().max_error_message;
    let bytes = &message.as_bytes()[..message.len().min(limit)];
    let len = u32::try_from(bytes.len()).map_err(io::Error::other)?;
    control.write_all(&0u32.to_ne_bytes())?;
    control.write_all(&len.to_ne_bytes())?;
    control.write_all(bytes)
}

fn read_start_reply(control: &mut UnixStream) -> io::Result<u32> {
    let mut value = [0u8; 4];
    control.read_exact(&mut value)?;
    let pid = u32::from_ne_bytes(value);
    if pid != 0 {
        return Ok(pid);
    }
    control.read_exact(&mut value)?;
    let len = u32::from_ne_bytes(value) as usize;
    if len > crate::shared::limits::SandboxLimits::default().max_error_message {
        return Err(invalid(
            "linked Firecracker jail error exceeds the configured limit",
        ));
    }
    let mut bytes = vec![0u8; len];
    control.read_exact(&mut bytes)?;
    Err(invalid(String::from_utf8_lossy(&bytes)))
}

pub(super) struct Control(UnixStream);

impl Control {
    pub(super) fn pair() -> io::Result<(Self, OwnedFd)> {
        let (local, remote) = UnixStream::pair()?;
        Ok((Self(local), remote.into()))
    }

    pub(super) async fn start(
        self,
        process: Arc<dyn ChildProcess>,
        launch: Launch,
        patience: Duration,
    ) -> SandboxResult<Arc<dyn ChildProcess>> {
        let operation = || -> io::Result<_> {
            let mut channel = self.0.try_clone()?;
            let body = serde_json::to_vec(&launch)?;
            let size = u32::try_from(body.len())
                .map_err(io::Error::other)?
                .to_ne_bytes();
            let (send, reply) = futures::channel::oneshot::channel();
            foundation_core::valtron::run_background_job(move || {
                let result = (|| {
                    channel.set_write_timeout(Some(patience))?;
                    channel.set_read_timeout(Some(patience))?;
                    channel.write_all(&size)?;
                    channel.write_all(&body)?;
                    read_start_reply(&mut channel)
                })();
                let _ = send.send(result);
            })
            .map_err(|error| io::Error::other(error.to_string()))?;
            Ok(reply)
        };
        let pid = operation()
            .map_err(|error| io_error(&error))?
            .await
            .map_err(|error| io_error(&error))?
            .map_err(|error| io_error(&error))?;
        Ok(Arc::new(JailedChild {
            pid,
            process,
            control: self,
        }))
    }
}

impl Drop for Control {
    fn drop(&mut self) {
        let _ = self.0.shutdown(Shutdown::Write);
    }
}

fn io_error(error: &dyn std::fmt::Display) -> SandboxError {
    SandboxError::Io {
        op: "supervise linked Firecracker jail".into(),
        message: error.to_string(),
    }
}

struct JailedChild {
    pid: u32,
    process: Arc<dyn ChildProcess>,
    control: Control,
}

impl ChildProcess for JailedChild {
    fn pid(&self) -> u32 {
        self.pid
    }

    fn signal(&self, _signal: i32) -> SandboxResult<()> {
        if self.process.try_wait()?.is_none() {
            self.control
                .0
                .shutdown(Shutdown::Write)
                .map_err(|error| io_error(&error))?;
        }
        Ok(())
    }

    fn wait(&self) -> BoxFuture<'_, SandboxResult<ProcessExit>> {
        self.process.wait()
    }

    fn try_wait(&self) -> SandboxResult<Option<ProcessExit>> {
        self.process.try_wait()
    }
}
