//! Own the Java helper process separately from its request pipes.

use super::{protocol, DeviceError};
use std::{
    path::Path,
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
    sync::Mutex,
};

pub(super) struct Process {
    child: Mutex<Option<Child>>,
    pid: u32,
}

pub(super) struct Pipes {
    input: ChildStdin,
    output: ChildStdout,
    limit: usize,
}

impl Process {
    pub(super) fn spawn(
        java: &Path,
        jar: &Path,
        limit: usize,
    ) -> Result<(Self, Pipes), DeviceError> {
        let mut child = Command::new(java)
            .arg("-jar")
            .arg(jar)
            .arg(limit.to_string())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .map_err(|cause| DeviceError::Startup(cause.to_string()))?;
        let pid = child.id();
        let pipes = Pipes {
            input: child.stdin.take().expect("stdin was piped"),
            output: child.stdout.take().expect("stdout was piped"),
            limit,
        };
        Ok((
            Self {
                child: Mutex::new(Some(child)),
                pid,
            },
            pipes,
        ))
    }

    pub(super) fn pid(&self) -> u32 {
        self.pid
    }

    pub(super) fn close(&self) -> Result<(), DeviceError> {
        let mut state = self
            .child
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let Some(child) = state.as_mut() else {
            return Ok(());
        };
        if child.try_wait()?.is_none() {
            if let Err(cause) = child.kill() {
                if child.try_wait()?.is_none() {
                    return Err(cause.into());
                }
            }
            child.wait()?;
        }
        state.take();
        Ok(())
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        if let Err(error) = self.close() {
            tracing::error!(%error, pid = self.pid, "Could not reap the Android device helper.");
        }
    }
}

impl Pipes {
    pub(super) fn exchange(&mut self, request: &[u8]) -> Result<Vec<u8>, DeviceError> {
        protocol::write_frame(&mut self.input, request)?;
        protocol::read_frame(&mut self.output, self.limit)
    }
}
