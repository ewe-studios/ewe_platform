//! Start the linked monitor from a private launch channel.

#[cfg(feature = "cli")]
use std::mem::size_of;
use std::os::fd::OwnedFd;
#[cfg(feature = "cli")]
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::net::UnixDatagram;
use std::path::PathBuf;
use std::{ffi::OsString, io};

use serde::{Deserialize, Serialize};

use crate::shared::{ids::SandboxId, limits::SandboxLimits};

pub(crate) const MONITOR_ROLE: &str = "fc_monitor";
pub(crate) const MONITOR_CHANNEL: i32 = 5;
const JAILED_MONITOR_ROLE: &str = "firecracker";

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
    #[cfg(feature = "cli")]
    pub jailer: Result<super::jailer::Policy, String>,
    #[cfg(feature = "cli")]
    pub allow_unjailed: bool,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Launch {
    socket: String,
    id: SandboxId,
    log: String,
}

fn invalid(reason: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, reason)
}

/// Decode the exact argument prefix supplied by the upstream jailer.
///
/// Returns no monitor arguments for a normal operator invocation.
///
/// # Errors
/// Returns an invalid input error for a malformed monitor invocation.
pub fn jailed_monitor_arguments(args: &[OsString]) -> io::Result<Option<Vec<String>>> {
    if args.first().is_none_or(|flag| flag != "--id") {
        return Ok(None);
    }
    let [
        id_flag,
        id,
        start_flag,
        start,
        cpu_flag,
        cpu,
        parent_flag,
        parent,
        role,
    ] = args
    else {
        return Err(invalid("invalid jailed Firecracker launch"));
    };
    if start_flag != "--start-time-us"
        || cpu_flag != "--start-time-cpu-us"
        || parent_flag != "--parent-cpu-time-us"
        || role != JAILED_MONITOR_ROLE
    {
        return Err(invalid("invalid jailed Firecracker argument order"));
    }
    id.to_str()
        .and_then(|id| id.parse::<SandboxId>().ok())
        .ok_or_else(|| invalid("invalid jailed sandbox identifier"))?;
    for time in [start, cpu, parent] {
        let Some(time) = time.to_str() else {
            return Err(invalid("invalid jailed Firecracker timing"));
        };
        if !time.bytes().all(|byte| byte.is_ascii_digit()) || time.parse::<u64>().is_err() {
            return Err(invalid("invalid jailed Firecracker timing"));
        }
    }
    let mut monitor = vec![JAILED_MONITOR_ROLE.to_owned()];
    for arg in [
        id_flag,
        id,
        start_flag,
        start,
        cpu_flag,
        cpu,
        parent_flag,
        parent,
    ] {
        monitor.push(arg.to_string_lossy().into_owned());
    }
    monitor.extend(
        [
            "--api-sock",
            "/fc.sock",
            "--log-path",
            "/vmm.log",
            "--level",
            "Warning",
        ]
        .map(ToString::to_string),
    );
    Ok(Some(monitor))
}

#[cfg(feature = "cli")]
pub(crate) fn run_jailed(entry: MonitorEntry, args: &[OsString]) -> Option<i32> {
    match jailed_monitor_arguments(args) {
        Ok(None) => None,
        Ok(Some(args)) => {
            // SAFETY: This call only reads the effective user identifier.
            if std::process::id() != 1 || unsafe { libc::geteuid() } == 0 {
                eprintln!(
                    "ewe_sandbox: the jailed monitor requires a private PID and guest identity"
                );
                return Some(125);
            }
            if !(entry.has_filters)() {
                eprintln!("ewe_sandbox: linked Firecracker is missing a production filter");
                return Some(125);
            }
            Some(i32::from((entry.start)(&args)))
        }
        Err(error) => {
            eprintln!("ewe_sandbox: {error}");
            Some(125)
        }
    }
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
