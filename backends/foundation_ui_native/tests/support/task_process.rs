//! Shared `TaskOutput` test doubles for task integration tests.

use std::{io, sync::Mutex};

use foundation_tasks::{OutputStream, TaskOutput};
use futures_util::future::BoxFuture;

/// Captures task output bytes in memory for assertions.
#[derive(Default)]
pub(crate) struct Capture(pub(crate) Mutex<Vec<u8>>);

impl TaskOutput for Capture {
    fn write<'a>(&'a self, _: OutputStream, bytes: &'a [u8]) -> BoxFuture<'a, io::Result<()>> {
        Box::pin(async move {
            self.0.lock().unwrap().extend_from_slice(bytes);
            Ok(())
        })
    }

    fn flush(&self) -> BoxFuture<'_, io::Result<()>> {
        Box::pin(async { Ok(()) })
    }
}

/// Discards all task output bytes.
#[derive(Default)]
pub(crate) struct DiscardOutput;

impl TaskOutput for DiscardOutput {
    fn write<'a>(&'a self, _: OutputStream, _: &'a [u8]) -> BoxFuture<'a, io::Result<()>> {
        Box::pin(async { Ok(()) })
    }

    fn flush(&self) -> BoxFuture<'_, io::Result<()>> {
        Box::pin(async { Ok(()) })
    }
}
