//! Read handle to durable event streams configured on [`PromiseServer`](crate::promises::PromiseServer).

use crate::promises::hooks::types::HookError;
use foundation_core::durable::streams::shared::{
    DurableService, DurableStream, ReadPage, ReadRequest, StreamHead, StreamName,
};
use futures::future::BoxFuture;
use std::collections::BTreeMap;
use std::sync::Arc;

/// Read handle to durable event streams (`audit`, `quarantine`, and registered prefix streams).
#[derive(Clone, Default)]
pub struct DurableEventStreams {
    services: BTreeMap<StreamName, Arc<DurableService<DurableStream>>>,
}

impl DurableEventStreams {
    /// Builds a [`DurableEventStreams`] registry from configured per-stream services.
    #[must_use]
    pub const fn new(services: BTreeMap<StreamName, Arc<DurableService<DurableStream>>>) -> Self {
        Self { services }
    }

    /// Returns the standard `"audit"` durable stream name.
    ///
    /// # Panics
    ///
    /// Never panics because `"audit"` is a valid [`StreamName`].
    #[must_use]
    pub fn audit_stream_name() -> StreamName {
        StreamName::parse("audit").expect("static audit stream name is valid")
    }

    /// Returns the standard `"quarantine"` durable stream name.
    ///
    /// # Panics
    ///
    /// Never panics because `"quarantine"` is a valid [`StreamName`].
    #[must_use]
    pub fn quarantine_stream_name() -> StreamName {
        StreamName::parse("quarantine").expect("static quarantine stream name is valid")
    }

    /// Returns the standard `"approval-requests"` durable stream name.
    ///
    /// # Panics
    ///
    /// Never panics because `"approval-requests"` is a valid [`StreamName`].
    #[must_use]
    pub fn approval_requests_stream_name() -> StreamName {
        StreamName::parse("approval-requests")
            .expect("static approval-requests stream name is valid")
    }

    /// Returns the [`DurableService`] backing `stream_name`, if registered.
    #[must_use]
    pub fn service_for(
        &self,
        stream_name: &StreamName,
    ) -> Option<Arc<DurableService<DurableStream>>> {
        self.services.get(stream_name).cloned()
    }

    /// Reads one bounded page from `stream_name`.
    pub fn read<'a>(
        &'a self,
        stream_name: &'a StreamName,
        req: ReadRequest,
    ) -> BoxFuture<'a, Result<ReadPage, HookError>> {
        Box::pin(async move {
            let service = self.services.get(stream_name).ok_or_else(|| {
                HookError::Stream(format!(
                    "event stream '{}' is not configured",
                    stream_name.as_str()
                ))
            })?;
            service
                .read(stream_name, req)
                .await
                .map_err(|err| HookError::Stream(err.to_string()))
        })
    }

    /// Reads stream metadata for `stream_name`.
    pub fn head<'a>(
        &'a self,
        stream_name: &'a StreamName,
    ) -> BoxFuture<'a, Result<StreamHead, HookError>> {
        Box::pin(async move {
            let service = self.services.get(stream_name).ok_or_else(|| {
                HookError::Stream(format!(
                    "event stream '{}' is not configured",
                    stream_name.as_str()
                ))
            })?;
            service
                .head(stream_name)
                .await
                .map_err(|err| HookError::Stream(err.to_string()))
        })
    }
}
