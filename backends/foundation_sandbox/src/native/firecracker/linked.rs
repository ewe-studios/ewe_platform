//! Start the linked monitor from a private launch channel.

use std::io;
#[cfg(feature = "cli")]
use std::mem::size_of;
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::net::UnixDatagram;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::shared::{ids::SandboxId, limits::SandboxLimits};

pub(crate) const MONITOR_ROLE: &str = "fc_monitor";
pub(crate) const MONITOR_CHANNEL: i32 = 5;

/// The linked runtime provided by the Linux product executable.
#[derive(Clone, Copy)]
pub struct MonitorEntry {
    /// The stable version of the linked monitor.
    pub version: &'static str,
    /// Confirm that each required default filter has instructions.
    pub has_filters: fn() -> bool,
    /// Run the upstream monitor with its normal argument parser.
    pub start: fn(&[String]) -> u8,
}

#[derive(Clone)]
pub(crate) struct LinkedRuntime {
    pub program: PathBuf,
    pub version: &'static str,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Launch {
    socket: String,
    id: SandboxId,
    log: String,
}

/// Check the Linux device and discard an empty test virtual machine.
pub(crate) async fn check_kvm(
    files: &foundation_nativeapis::native::vfs::NativeFs,
) -> io::Result<()> {
    let device = files
        .canonicalize_path_async(PathBuf::from("/dev/kvm"))
        .await
        .map_err(|error| io::Error::other(error.current_context().to_string()))?;
    let (complete, result) = futures::channel::oneshot::channel();
    foundation_core::valtron::run_background_job(move || {
        let _ = complete.send(check_kvm_device(&device));
    })
    .map_err(|error| io::Error::other(error.to_string()))?;
    result.await.map_err(io::Error::other)?
}

fn check_kvm_device(device: &std::path::Path) -> io::Result<()> {
    const GET_API_VERSION: libc::c_ulong = 0xae00;
    const CREATE_VM: libc::c_ulong = 0xae01;
    const API_VERSION: libc::c_int = 12;

    let file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(device)?;
    // SAFETY: The open device owns the descriptor. This command has no pointer argument.
    let version = unsafe { libc::ioctl(file.as_raw_fd(), GET_API_VERSION, 0) };
    if version < 0 {
        return Err(io::Error::last_os_error());
    }
    if version != API_VERSION {
        return Err(io::Error::new(
            io::ErrorKind::Unsupported,
            format!("KVM API version {version}, expected {API_VERSION}"),
        ));
    }
    // SAFETY: Type zero requests an empty default virtual machine.
    let vm = unsafe { libc::ioctl(file.as_raw_fd(), CREATE_VM, 0) };
    if vm < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: A successful CREATE_VM returns a new owned descriptor.
    drop(unsafe { OwnedFd::from_raw_fd(vm) });
    Ok(())
}

fn invalid(reason: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, reason)
}

pub(crate) fn channel(args: &[String]) -> io::Result<OwnedFd> {
    let [api_arg, socket, id_arg, id, log_arg, log, level_arg, level] = args else {
        return Err(invalid("invalid linked Firecracker launch"));
    };
    if api_arg != "--api-sock"
        || id_arg != "--id"
        || log_arg != "--log-path"
        || level_arg != "--level"
        || level != "Warning"
    {
        return Err(invalid("invalid linked Firecracker launch"));
    }
    let data = serde_json::to_vec(&Launch {
        socket: socket.clone(),
        id: id
            .parse()
            .map_err(|_| invalid("invalid sandbox identifier"))?,
        log: log.clone(),
    })?;
    if data.len() > SandboxLimits::default().max_message_bytes {
        return Err(invalid("the linked Firecracker launch is too large"));
    }
    let (parent, child) = UnixDatagram::pair()?;
    if parent.send(&data)? != data.len() {
        return Err(io::Error::new(
            io::ErrorKind::WriteZero,
            "incomplete monitor request",
        ));
    }
    Ok(child.into())
}

#[cfg(feature = "cli")]
pub(crate) fn run(entry: Option<MonitorEntry>) -> i32 {
    let result = (|| {
        let entry = entry.ok_or_else(|| invalid("this host has no linked Firecracker monitor"))?;
        let launch = receive()?;
        if !(entry.has_filters)() {
            return Err(invalid("linked Firecracker is missing a production filter"));
        }
        let args = [
            "firecracker".into(),
            "--api-sock".into(),
            launch.socket,
            "--id".into(),
            launch.id.to_string(),
            "--log-path".into(),
            launch.log,
            "--level".into(),
            "Warning".into(),
        ];
        Ok(i32::from((entry.start)(&args)))
    })();
    match result {
        Ok(status) => status,
        Err(error) => {
            eprintln!("agent_sandbox: {error}");
            125
        }
    }
}

#[cfg(feature = "cli")]
fn receive() -> io::Result<Launch> {
    // SAFETY: This call tests the descriptor number without taking ownership.
    if unsafe { libc::fcntl(MONITOR_CHANNEL, libc::F_GETFD) } < 0 {
        return Err(invalid(
            "linked Firecracker requires the private parent channel",
        ));
    }
    // SAFETY: Ownership of the open channel passes to the monitor on exec.
    let channel = unsafe { UnixDatagram::from_raw_fd(MONITOR_CHANNEL) };
    let mut credentials = libc::ucred {
        pid: 0,
        uid: 0,
        gid: 0,
    };
    let mut length = libc::socklen_t::try_from(size_of::<libc::ucred>())
        .map_err(|_| invalid("invalid process credential size"))?;
    // SAFETY: The credential and length pointers address valid writable memory.
    let status = unsafe {
        libc::getsockopt(
            channel.as_raw_fd(),
            libc::SOL_SOCKET,
            libc::SO_PEERCRED,
            (&raw mut credentials).cast(),
            &raw mut length,
        )
    };
    // SAFETY: These functions read the process identity.
    let parent = unsafe { libc::getppid() };
    let uid = unsafe { libc::geteuid() };
    if status < 0 || credentials.pid != parent || credentials.uid != uid {
        return Err(invalid("linked Firecracker launch has no verified parent"));
    }
    let mut buffer = vec![0; SandboxLimits::default().max_message_bytes + 1];
    let count = channel.recv(&mut buffer)?;
    if count == buffer.len() {
        return Err(invalid("the linked Firecracker launch is too large"));
    }
    let launch: Launch = serde_json::from_slice(&buffer[..count])?;
    let socket = std::path::Path::new(&launch.socket);
    let log = std::path::Path::new(&launch.log);
    if !socket.is_absolute()
        || socket.parent() != log.parent()
        || !socket.ends_with("fc.sock")
        || !log.ends_with("vmm.log")
    {
        return Err(invalid(
            "linked Firecracker paths must name files in one run directory",
        ));
    }
    Ok(launch)
}
