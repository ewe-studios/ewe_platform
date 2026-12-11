//! Private local byte streams with overlapped Windows operations.

mod operation;
mod security;

use std::{
    io::{self, Read, Write},
    os::windows::io::{AsRawHandle as _, FromRawHandle as _, OwnedHandle},
    ptr::{null, null_mut},
    sync::{Arc, Mutex},
    time::Duration,
};

use windows_sys::Win32::{
    Foundation::{
        ERROR_BROKEN_PIPE, ERROR_NO_DATA, ERROR_PIPE_BUSY, ERROR_PIPE_CONNECTED,
        ERROR_PIPE_NOT_CONNECTED, INVALID_HANDLE_VALUE,
    },
    Storage::FileSystem::{
        CreateFileW, FILE_FLAG_FIRST_PIPE_INSTANCE, FILE_FLAG_OVERLAPPED, FILE_READ_ATTRIBUTES,
        FILE_READ_DATA, FILE_WRITE_DATA, OPEN_EXISTING, PIPE_ACCESS_DUPLEX, READ_CONTROL,
        SECURITY_IDENTIFICATION, SECURITY_SQOS_PRESENT, SYNCHRONIZE,
    },
    System::Pipes::{
        CreateNamedPipeW, WaitNamedPipeW, PIPE_REJECT_REMOTE_CLIENTS, PIPE_UNLIMITED_INSTANCES,
    },
};

pub use operation::PipeWaker;
pub use security::current_account_sid;

use operation::{Kind, Operation};
use security::{pipe_descriptor, verify_pipe_owner};

/// A short local pipe name. The native boundary supplies the local device prefix.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowsPipeName(String);

impl WindowsPipeName {
    /// Validates an ASCII name without separators.
    ///
    /// # Errors
    /// Returns invalid input for a name Windows cannot use in the local pipe namespace.
    pub fn new(name: String) -> io::Result<Self> {
        // The Win32 path limit includes the nine-character local pipe prefix.
        if name.is_empty()
            || name.len() > 247
            || !name
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "invalid local named pipe name",
            ));
        }
        Ok(Self(name))
    }

    /// The validated short name without the local Windows prefix.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    fn wide_path(&self) -> Vec<u16> {
        format!(r"\\.\pipe\{}", self.0)
            .encode_utf16()
            .chain([0])
            .collect()
    }
}

/// The private pipe listener. It retains one instance until the next instance binds.
pub struct PrivatePipeListener {
    name: WindowsPipeName,
    account: String,
    chunk_bytes: usize,
    pending: Mutex<PendingAccept>,
}

struct PendingAccept {
    handle: Arc<OwnedHandle>,
    operation: Operation,
    connected: bool,
}

impl PrivatePipeListener {
    /// Claims the name exclusively and starts waiting for a client.
    ///
    /// # Errors
    /// Returns a Windows error, including access denied if the name is occupied.
    pub fn bind(name: WindowsPipeName, chunk_bytes: usize) -> io::Result<Self> {
        validate_chunk(chunk_bytes)?;
        let account = current_account_sid()?;
        let pending = PendingAccept::new(&name, &account, chunk_bytes, true)?;
        Ok(Self {
            name,
            account,
            chunk_bytes,
            pending: Mutex::new(pending),
        })
    }

    /// The next accepted private stream.
    ///
    /// # Errors
    /// Returns `WouldBlock` if no client is connected, or a Windows pipe error.
    pub fn accept(&self) -> io::Result<PrivatePipeStream> {
        let mut pending = self
            .pending
            .lock()
            .map_err(|_| io::Error::other("Windows named pipe lock poisoned"))?;
        if !pending.connected && !pending.operation.pending() {
            *pending = PendingAccept::new(&self.name, &self.account, self.chunk_bytes, false)?;
        }
        if !pending.connected {
            match pending.operation.finish() {
                Ok(_) => pending.connected = true,
                Err(error)
                    if is_code(&error, ERROR_NO_DATA) || is_code(&error, ERROR_BROKEN_PIPE) =>
                {
                    *pending =
                        PendingAccept::new(&self.name, &self.account, self.chunk_bytes, false)?;
                    return Err(io::ErrorKind::WouldBlock.into());
                }
                Err(error) => return Err(error),
            }
        }
        let connection = PrivatePipeStream::new(Arc::clone(&pending.handle), self.chunk_bytes)?;
        // Add the new instance before releasing the previous handle.
        *pending = PendingAccept::new(&self.name, &self.account, self.chunk_bytes, false)?;
        Ok(connection)
    }
}

impl PendingAccept {
    fn new(name: &WindowsPipeName, account: &str, bytes: usize, first: bool) -> io::Result<Self> {
        let path = name.wide_path();
        let descriptor = pipe_descriptor(account)?;
        let access = PIPE_ACCESS_DUPLEX
            | FILE_FLAG_OVERLAPPED
            | if first {
                FILE_FLAG_FIRST_PIPE_INSTANCE
            } else {
                0
            };
        let bytes = u32::try_from(bytes).map_err(invalid_chunk)?;
        // SAFETY: The path and descriptor stay live for the call. The handle is not inheritable.
        let handle = unsafe {
            CreateNamedPipeW(
                path.as_ptr(),
                access,
                PIPE_REJECT_REMOTE_CLIENTS,
                PIPE_UNLIMITED_INSTANCES,
                bytes,
                bytes,
                0,
                &descriptor.attributes(),
            )
        };
        if handle == INVALID_HANDLE_VALUE {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: CreateNamedPipeW returned a new owned handle.
        let handle = Arc::new(unsafe { OwnedHandle::from_raw_handle(handle) });
        let mut operation = Operation::new(Arc::clone(&handle), 0)?;
        let connected = match operation.start(Kind::Accept, 0) {
            Ok(_) => true,
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => false,
            Err(error) if is_code(&error, ERROR_PIPE_CONNECTED) => true,
            Err(error) => return Err(error),
        };
        Ok(Self {
            handle,
            operation,
            connected,
        })
    }
}

#[derive(Clone)]
/// A connected byte stream with at most one outstanding operation in each direction.
pub struct PrivatePipeStream {
    read: Arc<Mutex<ReadSide>>,
    write: Arc<Mutex<WriteSide>>,
}

struct WriteSide {
    operation: Operation,
    length: usize,
}

struct ReadSide {
    operation: Operation,
    offset: usize,
    available: usize,
}

impl std::fmt::Debug for PrivatePipeStream {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PrivatePipeStream")
            .finish_non_exhaustive()
    }
}

impl PrivatePipeStream {
    /// Connects and verifies the connected pipe object's owner before exposing the stream.
    ///
    /// # Errors
    /// Returns access denied for another owner's pipe, or an open or wait error.
    pub fn connect(
        name: &WindowsPipeName,
        chunk_bytes: usize,
        timeout: Duration,
    ) -> io::Result<Self> {
        validate_chunk(chunk_bytes)?;
        let path = name.wide_path();
        let account = current_account_sid()?;
        let open = || {
            // SAFETY: The path has a terminator and the output handle is either new or invalid.
            unsafe {
                CreateFileW(
                    path.as_ptr(),
                    FILE_READ_DATA
                        | FILE_WRITE_DATA
                        | FILE_READ_ATTRIBUTES
                        | READ_CONTROL
                        | SYNCHRONIZE,
                    0,
                    null(),
                    OPEN_EXISTING,
                    FILE_FLAG_OVERLAPPED | SECURITY_IDENTIFICATION | SECURITY_SQOS_PRESENT,
                    null_mut(),
                )
            }
        };
        let mut handle = open();
        if handle == INVALID_HANDLE_VALUE {
            let error = io::Error::last_os_error();
            if !is_code(&error, ERROR_PIPE_BUSY) || timeout.is_zero() {
                return Err(error);
            }
            // Zero is a server-configured wait. Keep a caller's nonzero limit.
            let milliseconds = u32::try_from(timeout.as_millis())
                .unwrap_or(u32::MAX - 1)
                .clamp(1, u32::MAX - 1);
            // SAFETY: The path stays live for this bounded wait at the connection boundary.
            if unsafe { WaitNamedPipeW(path.as_ptr(), milliseconds) } == 0 {
                return Err(io::Error::last_os_error());
            }
            handle = open();
            if handle == INVALID_HANDLE_VALUE {
                return Err(io::Error::last_os_error());
            }
        }
        // SAFETY: CreateFileW returned a new owned handle.
        let handle = unsafe { OwnedHandle::from_raw_handle(handle) };
        verify_pipe_owner(handle.as_raw_handle(), &account)?;
        Self::new(Arc::new(handle), chunk_bytes)
    }

    fn new(handle: Arc<OwnedHandle>, bytes: usize) -> io::Result<Self> {
        let read = ReadSide {
            operation: Operation::new(Arc::clone(&handle), bytes)?,
            offset: 0,
            available: 0,
        };
        Ok(Self {
            read: Arc::new(Mutex::new(read)),
            write: Arc::new(Mutex::new(WriteSide {
                operation: Operation::new(handle, bytes)?,
                length: 0,
            })),
        })
    }

    /// Returns true if a read can make progress or observe an error.
    #[must_use]
    pub fn readable(&self) -> bool {
        self.read.lock().map_or(true, |state| {
            state.available > state.offset || state.operation.ready()
        })
    }

    /// Returns true if a write can make progress or observe an error.
    #[must_use]
    pub fn writable(&self) -> bool {
        self.write
            .lock()
            .map_or(true, |state| state.operation.ready())
    }

    /// Wakes once when a read may progress.
    pub fn set_read_waker(&self, wake: &PipeWaker) {
        if let Ok(state) = self.read.lock() {
            state.operation.register(Arc::clone(wake));
        }
        if self.readable() {
            wake();
        }
    }

    /// Wakes once when a write may progress.
    pub fn set_write_waker(&self, wake: &PipeWaker) {
        if let Ok(state) = self.write.lock() {
            state.operation.register(Arc::clone(wake));
        }
        if self.writable() {
            wake();
        }
    }
}

impl Read for PrivatePipeStream {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        if buffer.is_empty() {
            return Ok(0);
        }
        let mut state = self
            .read
            .lock()
            .map_err(|_| io::Error::other("Windows named pipe lock poisoned"))?;
        if state.available == state.offset {
            let length = buffer.len().min(state.operation.buffer.len());
            let result = if state.operation.pending() {
                state.operation.finish()
            } else {
                state.operation.start(Kind::Read, length)
            };
            state.available = match result {
                Ok(size) => size,
                Err(error)
                    if is_code(&error, ERROR_BROKEN_PIPE)
                        || is_code(&error, ERROR_PIPE_NOT_CONNECTED) =>
                {
                    return Ok(0)
                }
                Err(error) => return Err(error),
            };
            state.offset = 0;
        }
        let length = buffer.len().min(state.available - state.offset);
        buffer[..length]
            .copy_from_slice(&state.operation.buffer[state.offset..state.offset + length]);
        state.offset += length;
        Ok(length)
    }
}

impl Write for PrivatePipeStream {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        if buffer.is_empty() {
            return Ok(0);
        }
        let mut state = self
            .write
            .lock()
            .map_err(|_| io::Error::other("Windows named pipe lock poisoned"))?;
        if state.operation.pending() {
            if buffer.get(..state.length) != Some(&state.operation.buffer[..state.length]) {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "retry a pending named pipe write with the same bytes",
                ));
            }
            return state.operation.finish();
        }
        let length = buffer.len().min(state.operation.buffer.len());
        state.length = length;
        state.operation.buffer[..length].copy_from_slice(&buffer[..length]);
        state.operation.start(Kind::Write, length)
    }

    fn flush(&mut self) -> io::Result<()> {
        // Each write reports success only after the kernel accepts its bytes.
        Ok(())
    }
}

fn is_code(error: &io::Error, code: u32) -> bool {
    error.raw_os_error() == i32::try_from(code).ok()
}

fn validate_chunk(chunk_bytes: usize) -> io::Result<()> {
    let bytes = u32::try_from(chunk_bytes).map_err(invalid_chunk)?;
    if bytes == 0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "empty Windows pipe buffer",
        ));
    }
    Ok(())
}

fn invalid_chunk(error: std::num::TryFromIntError) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, error)
}
