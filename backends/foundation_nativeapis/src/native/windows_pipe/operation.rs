use std::{
    ffi::c_void,
    io,
    os::windows::io::{AsRawHandle as _, FromRawHandle as _, OwnedHandle},
    ptr::{null, null_mut},
    sync::{Arc, Mutex},
};

use windows_sys::Win32::{
    Foundation::{ERROR_IO_INCOMPLETE, ERROR_IO_PENDING, WAIT_OBJECT_0},
    Storage::FileSystem::{ReadFile, WriteFile},
    System::{
        Pipes::ConnectNamedPipe,
        Threading::{
            CloseThreadpoolWait, CreateEventW, CreateThreadpoolWait,
            DisassociateCurrentThreadFromCallback, ResetEvent, SetThreadpoolWait,
            WaitForSingleObject, WaitForThreadpoolWaitCallbacks, PTP_CALLBACK_INSTANCE, PTP_WAIT,
        },
        IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED},
    },
};

pub type PipeWaker = Arc<dyn Fn() + Send + Sync>;

type WakerState = Mutex<Option<PipeWaker>>;

struct Signal {
    handle: OwnedHandle,
    wait: PTP_WAIT,
    wake: Box<WakerState>,
}

unsafe extern "system" fn wake_operation(
    instance: PTP_CALLBACK_INSTANCE,
    context: *mut c_void,
    _: PTP_WAIT,
    _: u32,
) {
    // SAFETY: Signal unregisters and drains callbacks before freeing this state.
    let state = unsafe { &*context.cast::<WakerState>() };
    let callback = state
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .take();
    // SAFETY: The callback no longer accesses the wait context after taking the waker.
    unsafe { DisassociateCurrentThreadFromCallback(instance) };
    if let Some(callback) = callback {
        if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| callback())).is_err() {
            tracing::error!("Windows named pipe readiness callback panicked");
        }
    }
}

impl Signal {
    fn new() -> io::Result<Self> {
        // SAFETY: This creates an unnamed, non-inheritable manual-reset event.
        let event = unsafe { CreateEventW(null(), 1, 0, null()) };
        if event.is_null() {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: CreateEventW returned a new owned handle.
        let handle = unsafe { OwnedHandle::from_raw_handle(event) };
        let mut wake = Box::new(Mutex::new(None));
        // SAFETY: The boxed context is stable through callback drain in Drop.
        let wait =
            unsafe { CreateThreadpoolWait(Some(wake_operation), (&raw mut *wake).cast(), null()) };
        if wait == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(Self { handle, wait, wake })
    }

    fn arm(&self) {
        // SAFETY: The wait object and event stay live until callback drain.
        unsafe { SetThreadpoolWait(self.wait, self.handle.as_raw_handle(), null()) };
    }

    fn is_set(&self) -> bool {
        // SAFETY: This checks a live event without waiting.
        unsafe { WaitForSingleObject(self.handle.as_raw_handle(), 0) == WAIT_OBJECT_0 }
    }

    fn disarm(&self) {
        // SAFETY: The wait object remains live. A null handle stops new callbacks.
        unsafe { SetThreadpoolWait(self.wait, null_mut(), null()) };
    }

    fn reset(&self) -> io::Result<()> {
        self.disarm();
        // SAFETY: The previous operation is finished and the event is live.
        if unsafe { ResetEvent(self.handle.as_raw_handle()) } == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }

    fn register(&self, wake: PipeWaker) {
        *self
            .wake
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(wake);
    }
}

impl Drop for Signal {
    fn drop(&mut self) {
        self.disarm();
        // SAFETY: Drain callbacks before the callback context or event is dropped.
        unsafe {
            WaitForThreadpoolWaitCallbacks(self.wait, 1);
            CloseThreadpoolWait(self.wait);
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum Kind {
    Accept,
    Read,
    Write,
}

pub(super) struct Operation {
    handle: Arc<OwnedHandle>,
    signal: Signal,
    data: Box<OVERLAPPED>,
    pub(super) buffer: Vec<u8>,
    pending: bool,
}

// SAFETY: An operation owns the kernel handle, stable buffer and OVERLAPPED.
// Only Windows accesses the pending memory. Callers serialize operation methods.
unsafe impl Send for Operation {}

impl Operation {
    pub(super) fn new(handle: Arc<OwnedHandle>, bytes: usize) -> io::Result<Self> {
        // SAFETY: A zeroed OVERLAPPED is valid before assigning its event.
        let mut data: Box<OVERLAPPED> = Box::new(unsafe { std::mem::zeroed() });
        let signal = Signal::new()?;
        data.hEvent = signal.handle.as_raw_handle();
        Ok(Self {
            handle,
            signal,
            data,
            buffer: vec![0; bytes],
            pending: false,
        })
    }

    pub(super) fn start(&mut self, kind: Kind, length: usize) -> io::Result<usize> {
        debug_assert!(!self.pending);
        self.signal.reset()?;
        let length = u32::try_from(length)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error))?;
        let handle = self.handle.as_raw_handle();
        // SAFETY: Buffer and operation state stay allocated until completion or Drop drains it.
        let success = unsafe {
            match kind {
                Kind::Accept => ConnectNamedPipe(handle, &raw mut *self.data),
                Kind::Read => ReadFile(
                    handle,
                    self.buffer.as_mut_ptr(),
                    length,
                    null_mut(),
                    &raw mut *self.data,
                ),
                Kind::Write => WriteFile(
                    handle,
                    self.buffer.as_ptr(),
                    length,
                    null_mut(),
                    &raw mut *self.data,
                ),
            }
        };
        if success != 0 {
            if matches!(kind, Kind::Accept) {
                return Ok(0);
            }
            self.pending = true;
            return self.finish();
        }
        let error = io::Error::last_os_error();
        if error.raw_os_error() == i32::try_from(ERROR_IO_PENDING).ok() {
            self.pending = true;
            self.signal.arm();
            return Err(io::ErrorKind::WouldBlock.into());
        }
        Err(error)
    }

    pub(super) fn pending(&self) -> bool {
        self.pending
    }

    pub(super) fn finish(&mut self) -> io::Result<usize> {
        debug_assert!(self.pending);
        let mut transferred = 0;
        // SAFETY: This operation is outstanding on this handle. This call does not block.
        let success = unsafe {
            GetOverlappedResult(
                self.handle.as_raw_handle(),
                &raw const *self.data,
                &raw mut transferred,
                0,
            )
        };
        if success != 0 {
            self.pending = false;
            return Ok(transferred as usize);
        }
        let error = io::Error::last_os_error();
        if error.raw_os_error() == i32::try_from(ERROR_IO_INCOMPLETE).ok() {
            return Err(io::ErrorKind::WouldBlock.into());
        }
        self.pending = false;
        Err(error)
    }

    pub(super) fn ready(&self) -> bool {
        !self.pending || self.signal.is_set()
    }

    pub(super) fn register(&self, wake: PipeWaker) {
        self.signal.register(wake);
    }
}

impl Drop for Operation {
    fn drop(&mut self) {
        if self.pending {
            let handle = self.handle.as_raw_handle();
            let data = &raw const *self.data;
            let mut transferred = 0;
            // SAFETY: This cancels only this operation. Wait before freeing buffers.
            unsafe {
                CancelIoEx(handle, data);
                GetOverlappedResult(handle, data, &raw mut transferred, 1);
            }
        }
    }
}
