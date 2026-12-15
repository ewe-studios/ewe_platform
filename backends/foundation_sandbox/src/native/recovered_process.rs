//! Hold a Linux process descriptor across the identity check and all later signals.

use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use crate::shared::error::{SandboxError, SandboxResult};
use crate::shared::host::{ChildProcess, ProcessExit};
use crate::shared::BoxFuture;
use foundation_context::Ctx;

pub(super) struct RecoveredProcess {
    pid: u32,
    descriptor: OwnedFd,
    ctx: Ctx,
    interval: Duration,
}

fn failure(op: &str) -> SandboxError {
    SandboxError::Io {
        op: op.into(),
        message: std::io::Error::last_os_error().to_string(),
    }
}

fn invalid_number(error: impl std::fmt::Display) -> SandboxError {
    SandboxError::Io {
        op: "convert Linux process or socket parameter".into(),
        message: error.to_string(),
    }
}

// A full listener queue must not block the restore of other guests.
#[cfg(feature = "cli")]
pub(crate) fn socket_owner(path: &Path) -> SandboxResult<Option<u32>> {
    match peer_owner(path) {
        Ok(Some(owner)) => Ok(u32::try_from(owner).ok()),
        Ok(None) => Err(socket_failure(
            path,
            &std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                "the socket belongs to a different user",
            ),
        )
        .into()),
        Err(error)
            if matches!(
                error.kind(),
                std::io::ErrorKind::NotFound | std::io::ErrorKind::ConnectionRefused
            ) =>
        {
            Ok(None)
        }
        Err(error) => Err(socket_failure(path, &error).into()),
    }
}

fn socket_failure(path: &Path, error: &std::io::Error) -> SandboxError {
    SandboxError::Io {
        op: format!("read the owner of {}", path.display()),
        message: error.to_string(),
    }
}

fn peer_owner(path: &Path) -> std::io::Result<Option<i32>> {
    let bytes = path.as_os_str().as_bytes();
    // SAFETY: Zero fills the address and supplies the final string terminator.
    let mut address: libc::sockaddr_un = unsafe { std::mem::zeroed() };
    if bytes.len() >= address.sun_path.len() || bytes.contains(&0) {
        return Ok(None);
    }
    address.sun_family =
        libc::sa_family_t::try_from(libc::AF_UNIX).map_err(std::io::Error::other)?;
    for (out, byte) in address.sun_path.iter_mut().zip(bytes) {
        *out = libc::c_char::from_ne_bytes([*byte]);
    }
    // SAFETY: The kernel returns a new socket or a negative error.
    let raw = unsafe {
        libc::socket(
            libc::AF_UNIX,
            libc::SOCK_STREAM | libc::SOCK_NONBLOCK | libc::SOCK_CLOEXEC,
            0,
        )
    };
    if raw < 0 {
        return Err(std::io::Error::last_os_error());
    }
    // SAFETY: This scope owns the new descriptor.
    let socket = unsafe { OwnedFd::from_raw_fd(raw) };
    let address_len = libc::socklen_t::try_from(std::mem::size_of_val(&address))
        .map_err(std::io::Error::other)?;
    // SAFETY: The address is a complete local socket address.
    if unsafe {
        libc::connect(
            socket.as_raw_fd(),
            std::ptr::from_ref(&address).cast(),
            address_len,
        )
    } != 0
    {
        return Err(std::io::Error::last_os_error());
    }
    let mut peer = libc::ucred {
        pid: 0,
        uid: 0,
        gid: 0,
    };
    let expected =
        libc::socklen_t::try_from(std::mem::size_of_val(&peer)).map_err(std::io::Error::other)?;
    let mut length = expected;
    // SAFETY: The output pointer and length describe the writable credential buffer.
    if unsafe {
        libc::getsockopt(
            socket.as_raw_fd(),
            libc::SOL_SOCKET,
            libc::SO_PEERCRED,
            std::ptr::from_mut(&mut peer).cast(),
            std::ptr::from_mut(&mut length),
        )
    } != 0
    {
        return Err(std::io::Error::last_os_error());
    }
    // SAFETY: This call reads the effective user of this operator.
    let owner = unsafe { libc::geteuid() };
    Ok((length == expected && peer.uid == owner).then_some(peer.pid))
}

impl RecoveredProcess {
    pub(super) fn open(
        ctx: Ctx,
        pid: u32,
        sockets: &[&Path],
        interval: Duration,
    ) -> SandboxResult<Option<Arc<dyn ChildProcess>>> {
        let Ok(number) = i32::try_from(pid) else {
            return Ok(None);
        };
        if number <= 1 || sockets.is_empty() || interval.is_zero() {
            return Ok(None);
        }
        // SAFETY: The call takes only scalar arguments. Pin the process before checking its sockets.
        let raw = unsafe { libc::syscall(libc::SYS_pidfd_open, number, 0) };
        if raw < 0 {
            return Err(failure("open guest process descriptor").into());
        }
        let raw = libc::c_int::try_from(raw).map_err(invalid_number)?;
        // SAFETY: The kernel returns a new file descriptor on success.
        let descriptor = unsafe { OwnedFd::from_raw_fd(raw) };
        for socket in sockets {
            if peer_owner(socket).map_err(|error| socket_failure(socket, &error))? != Some(number) {
                return Ok(None);
            }
        }
        Ok(Some(Arc::new(Self {
            pid,
            descriptor,
            ctx,
            interval,
        })))
    }
}

impl ChildProcess for RecoveredProcess {
    fn pid(&self) -> u32 {
        self.pid
    }

    fn signal(&self, signal: i32) -> SandboxResult<()> {
        // SAFETY: The descriptor stays open. The kernel supplies the signal information.
        if unsafe {
            libc::syscall(
                libc::SYS_pidfd_send_signal,
                self.descriptor.as_raw_fd(),
                signal,
                std::ptr::null::<libc::siginfo_t>(),
                0,
            )
        } < 0
        {
            return Err(failure("signal recovered guest").into());
        }
        Ok(())
    }

    fn try_wait(&self) -> SandboxResult<Option<ProcessExit>> {
        let mut fd = libc::pollfd {
            fd: self.descriptor.as_raw_fd(),
            events: libc::POLLIN,
            revents: 0,
        };
        // SAFETY: The call checks one live descriptor and returns at once.
        match unsafe { libc::poll(std::ptr::from_mut(&mut fd), 1, 0) } {
            -1 => Err(failure("check recovered guest exit").into()),
            0 => Ok(None),
            // Only the original parent can collect the exit status.
            _ => Ok(Some(ProcessExit {
                code: None,
                signal: None,
            })),
        }
    }

    fn wait(&self) -> BoxFuture<'_, SandboxResult<ProcessExit>> {
        Box::pin(async move {
            let timer = self
                .ctx
                .require_env()
                .ok()
                .and_then(|env| env.timer())
                .ok_or(SandboxError::HostNotConfigured)?;
            loop {
                if let Some(exit) = self.try_wait()? {
                    return Ok(exit);
                }
                timer
                    .sleep_until(self.ctx.clone(), self.ctx.clock().now() + self.interval)
                    .await;
            }
        })
    }
}
