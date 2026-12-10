//! Windows private control transport over a named pipe.

use std::{
    io::{self, Read, Write},
    net::{Ipv4Addr, SocketAddr},
    path::Path,
    time::Duration,
};

use foundation_context::Ctx;
use foundation_nativeapis::native::{
    vfs::NativeFs,
    windows_pipe::{current_account_sid, PrivatePipeListener, PrivatePipeStream},
};
use foundation_netio::native::connection::{
    Acceptor, ConnWaker, Connection, Connector, OverlayReadWrite,
};
use sha2::{Digest as _, Sha256};

use crate::shared::error::{SandboxError, SandboxResult};

pub use foundation_nativeapis::native::windows_pipe::WindowsPipeName;

/// Derives a pipe name from the canonical configuration root and current Windows account.
///
/// # Errors
/// Returns a native filesystem or account error if either identity cannot be determined.
pub async fn for_config_root(ctx: &Ctx, path: &Path) -> SandboxResult<WindowsPipeName> {
    let filesystem = ctx
        .get::<NativeFs>()
        .ok_or(SandboxError::HostNotConfigured)?;
    let canonical = filesystem
        .canonicalize_path_async(path.to_path_buf())
        .await
        .map_err(|error| SandboxError::Io {
            op: "derive private pipe".to_string(),
            message: error.to_string(),
        })?;
    let sid = current_account_sid().map_err(|error| SandboxError::Io {
        op: "derive private pipe".to_string(),
        message: error.to_string(),
    })?;
    let mut hash = Sha256::new();
    hash.update(sid.as_bytes());
    hash.update([0]);
    hash.update(canonical.as_os_str().as_encoded_bytes());
    WindowsPipeName::new(format!("ewe-sandbox-{:x}", hash.finalize())).map_err(|error| {
        SandboxError::Io {
            op: "derive private pipe".to_string(),
            message: error.to_string(),
        }
        .into()
    })
}

pub(super) struct PipeConnector {
    pub(super) name: WindowsPipeName,
    pub(super) chunk_bytes: usize,
    pub(super) timeout: Duration,
}

impl Connector for PipeConnector {
    fn connect(&self, _: &str, _: u16, timeout: Option<Duration>) -> io::Result<Connection> {
        let stream = PrivatePipeStream::connect(
            &self.name,
            self.chunk_bytes,
            timeout.unwrap_or(self.timeout),
        )?;
        Ok(Connection::Overlay(Box::new(PipeStream(stream))))
    }
}

pub(super) struct PipeAcceptor(pub(super) PrivatePipeListener);

impl Acceptor for PipeAcceptor {
    fn accept_connection(&self) -> io::Result<(Connection, SocketAddr)> {
        let stream = PipeStream(self.0.accept()?);
        Ok((Connection::Overlay(Box::new(stream)), internal_address()))
    }

    fn set_nonblocking(&self, _: bool) -> io::Result<()> {
        Ok(())
    }

    fn local_addr(&self) -> io::Result<SocketAddr> {
        Ok(internal_address())
    }
}

// The existing HTTP transport accepts SocketAddr metadata. The named pipe has
// no IP endpoint. Bound::local_addr never returns this internal placeholder.
fn internal_address() -> SocketAddr {
    SocketAddr::from((Ipv4Addr::UNSPECIFIED, 0))
}

#[derive(Debug)]
struct PipeStream(PrivatePipeStream);

impl Read for PipeStream {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.0.read(buffer)
    }
}

impl Write for PipeStream {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        self.0.write(buffer)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.0.flush()
    }
}

impl OverlayReadWrite for PipeStream {
    fn clone_box(&self) -> Box<dyn OverlayReadWrite> {
        Box::new(Self(self.0.clone()))
    }

    fn local_addr(&self) -> SocketAddr {
        internal_address()
    }

    fn peer_addr(&self) -> SocketAddr {
        internal_address()
    }

    fn set_read_waker(&self, wake: ConnWaker) {
        self.0.set_read_waker(&wake);
    }

    fn set_write_waker(&self, wake: ConnWaker) {
        self.0.set_write_waker(&wake);
    }

    fn readable(&self) -> bool {
        self.0.readable()
    }

    fn writable(&self) -> bool {
        self.0.writable()
    }

    fn should_pool(&self) -> bool {
        false
    }
}
