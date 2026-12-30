//! Type-erased [`PromiseServerHandle`] and lazy paginated `futures::Stream` iterators.

use crate::promises::core::PromiseServerError;
use core::pin::Pin;
use core::task::{Context, Poll};
use foundation_core::durable::promises::shared::{
    AncestrySnapshot, AuditDeleteFilter, AuditEventPage, AuditStreamFilter, DeadLetterPage,
    DeadLetterQuery, OperationalMetrics, OperationalMetricsQuery, Promise, PromiseAuditEvent,
    PromiseId, PromisePage, PromiseStreamFilter, QuarantineListQuery, QuarantinePage,
    QuarantineRecord,
};
use futures::future::BoxFuture;
use futures::Stream;
use std::collections::VecDeque;
use std::sync::Arc;

/// Internal object-safe backend for [`PromiseServerHandle`].
pub(crate) trait PromiseServerHandleBackend: Send + Sync {
    fn get_by_id(
        &self,
        id: PromiseId,
    ) -> BoxFuture<'_, Result<Option<Promise>, PromiseServerError>>;

    fn get_by_name<'a>(
        &'a self,
        unique_name: &'a str,
    ) -> BoxFuture<'a, Result<Option<Promise>, PromiseServerError>>;

    fn get_quarantine<'a>(
        &'a self,
        action_name: &'a str,
        version: &'a str,
        scope_key: &'a str,
    ) -> BoxFuture<'a, Result<Option<QuarantineRecord>, PromiseServerError>>;

    fn list_quarantines(
        self: Arc<Self>,
        query: QuarantineListQuery,
    ) -> BoxFuture<'static, Result<QuarantinePage, PromiseServerError>>;

    fn get_ancestry_latest<'a>(
        &'a self,
        ancestry_group_id: &'a str,
        exclude_promise_id: Option<PromiseId>,
    ) -> BoxFuture<'a, Result<AncestrySnapshot, PromiseServerError>>;

    fn get_operational_metrics(
        &self,
        query: OperationalMetricsQuery,
    ) -> BoxFuture<'_, Result<OperationalMetrics, PromiseServerError>>;

    fn list_dead_letters(
        &self,
        query: DeadLetterQuery,
    ) -> BoxFuture<'_, Result<DeadLetterPage, PromiseServerError>>;

    fn list_promises_page_owned(
        self: Arc<Self>,
        filter: PromiseStreamFilter,
        cursor: Option<String>,
    ) -> BoxFuture<'static, Result<PromisePage, PromiseServerError>>;

    fn list_audit_page_owned(
        self: Arc<Self>,
        filter: AuditStreamFilter,
        after_seq: Option<u64>,
    ) -> BoxFuture<'static, Result<AuditEventPage, PromiseServerError>>;

    fn delete_audit_logs(
        &self,
        filter: AuditDeleteFilter,
    ) -> BoxFuture<'_, Result<u64, PromiseServerError>>;
}

/// Type-erased handle exposing read, streaming, and audit-pruning operations on `PromiseServer`.
#[derive(Clone)]
pub struct PromiseServerHandle {
    backend: Arc<dyn PromiseServerHandleBackend>,
}

impl PromiseServerHandle {
    pub(crate) fn new(backend: Arc<dyn PromiseServerHandleBackend>) -> Self {
        Self { backend }
    }

    /// Reads one promise by deterministic [`PromiseId`].
    pub fn get_by_id(
        &self,
        id: PromiseId,
    ) -> BoxFuture<'_, Result<Option<Promise>, PromiseServerError>> {
        self.backend.get_by_id(id)
    }

    /// Reads one promise by `unique_name`.
    pub fn get_by_name<'a>(
        &'a self,
        unique_name: &'a str,
    ) -> BoxFuture<'a, Result<Option<Promise>, PromiseServerError>> {
        self.backend.get_by_name(unique_name)
    }

    /// Reads the quarantine record for `(action_name, version, scope_key)`, if any.
    pub fn get_quarantine<'a>(
        &'a self,
        action_name: &'a str,
        version: &'a str,
        scope_key: &'a str,
    ) -> BoxFuture<'a, Result<Option<QuarantineRecord>, PromiseServerError>> {
        self.backend.get_quarantine(action_name, version, scope_key)
    }

    /// Lists one bounded page of quarantine records matching `query`.
    pub fn list_quarantines(
        &self,
        query: QuarantineListQuery,
    ) -> BoxFuture<'static, Result<QuarantinePage, PromiseServerError>> {
        Arc::clone(&self.backend).list_quarantines(query)
    }

    /// Streams quarantine records matching `query` one bounded page at a time.
    #[must_use]
    pub fn stream_quarantines(&self, mut query: QuarantineListQuery) -> QuarantinePageStream {
        let initial_cursor = query.cursor.take();
        let remaining = query.limit;
        QuarantinePageStream {
            backend: Arc::clone(&self.backend),
            query,
            buffer: VecDeque::new(),
            next_cursor: initial_cursor,
            remaining,
            started: false,
            done: false,
            in_flight: None,
        }
    }

    /// Reads the current [`AncestrySnapshot`] for `ancestry_group_id`.
    pub fn get_ancestry_latest<'a>(
        &'a self,
        ancestry_group_id: &'a str,
        exclude_promise_id: Option<PromiseId>,
    ) -> BoxFuture<'a, Result<AncestrySnapshot, PromiseServerError>> {
        self.backend
            .get_ancestry_latest(ancestry_group_id, exclude_promise_id)
    }

    /// Computes operational promise and failure metrics matching `query`.
    pub fn get_operational_metrics(
        &self,
        query: OperationalMetricsQuery,
    ) -> BoxFuture<'_, Result<OperationalMetrics, PromiseServerError>> {
        self.backend.get_operational_metrics(query)
    }

    /// Lists dead-letter promises matching `query`.
    pub fn list_dead_letters(
        &self,
        query: DeadLetterQuery,
    ) -> BoxFuture<'_, Result<DeadLetterPage, PromiseServerError>> {
        self.backend.list_dead_letters(query)
    }

    /// Streams promises matching `filter` one bounded page at a time.
    #[must_use]
    pub fn stream_promises(&self, filter: PromiseStreamFilter) -> PromisePageStream {
        PromisePageStream {
            backend: Arc::clone(&self.backend),
            filter,
            buffer: VecDeque::new(),
            next_cursor: None,
            started: false,
            done: false,
            in_flight: None,
        }
    }

    /// Streams audit events matching `filter` one bounded page at a time.
    #[must_use]
    pub fn stream_audit_logs(&self, filter: AuditStreamFilter) -> AuditPageStream {
        AuditPageStream {
            backend: Arc::clone(&self.backend),
            filter,
            buffer: VecDeque::new(),
            next_after_seq: None,
            started: false,
            done: false,
            in_flight: None,
        }
    }

    /// Deletes audit log entries matching `filter` and returns the deleted row count.
    pub fn delete_audit_logs(
        &self,
        filter: AuditDeleteFilter,
    ) -> BoxFuture<'_, Result<u64, PromiseServerError>> {
        self.backend.delete_audit_logs(filter)
    }
}

/// Lazy paginated `futures::Stream` yielding [`Promise`] items in `(created_at ASC, id ASC)` order.
pub struct PromisePageStream {
    backend: Arc<dyn PromiseServerHandleBackend>,
    filter: PromiseStreamFilter,
    buffer: VecDeque<Promise>,
    next_cursor: Option<String>,
    started: bool,
    done: bool,
    in_flight: Option<BoxFuture<'static, Result<PromisePage, PromiseServerError>>>,
}

impl Stream for PromisePageStream {
    type Item = Result<Promise, PromiseServerError>;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = self.as_mut().get_mut();
        loop {
            if let Some(item) = this.buffer.pop_front() {
                return Poll::Ready(Some(Ok(item)));
            }
            if this.done {
                return Poll::Ready(None);
            }
            if this.in_flight.is_none() {
                if this.started && this.next_cursor.is_none() {
                    this.done = true;
                    return Poll::Ready(None);
                }
                this.started = true;
                let cursor = this.next_cursor.take();
                let filter = this.filter.clone();
                let backend = Arc::clone(&this.backend);
                this.in_flight = Some(backend.list_promises_page_owned(filter, cursor));
            }
            let Some(fut) = this.in_flight.as_mut() else {
                this.done = true;
                return Poll::Ready(None);
            };
            match fut.as_mut().poll(cx) {
                Poll::Pending => return Poll::Pending,
                Poll::Ready(Ok(page)) => {
                    this.in_flight = None;
                    this.next_cursor = page.next_cursor;
                    this.buffer.extend(page.items);
                    if this.buffer.is_empty() && this.next_cursor.is_none() {
                        this.done = true;
                        return Poll::Ready(None);
                    }
                }
                Poll::Ready(Err(err)) => {
                    this.in_flight = None;
                    this.done = true;
                    return Poll::Ready(Some(Err(err)));
                }
            }
        }
    }
}

/// Lazy paginated `futures::Stream` yielding [`PromiseAuditEvent`] items in ascending `seq` order.
pub struct AuditPageStream {
    backend: Arc<dyn PromiseServerHandleBackend>,
    filter: AuditStreamFilter,
    buffer: VecDeque<PromiseAuditEvent>,
    next_after_seq: Option<u64>,
    started: bool,
    done: bool,
    in_flight: Option<BoxFuture<'static, Result<AuditEventPage, PromiseServerError>>>,
}

impl Stream for AuditPageStream {
    type Item = Result<PromiseAuditEvent, PromiseServerError>;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = self.as_mut().get_mut();
        loop {
            if let Some(event) = this.buffer.pop_front() {
                return Poll::Ready(Some(Ok(event)));
            }
            if this.done {
                return Poll::Ready(None);
            }
            if this.in_flight.is_none() {
                if this.started && this.next_after_seq.is_none() {
                    this.done = true;
                    return Poll::Ready(None);
                }
                this.started = true;
                let after_seq = this.next_after_seq.take();
                let filter = this.filter.clone();
                let backend = Arc::clone(&this.backend);
                this.in_flight = Some(backend.list_audit_page_owned(filter, after_seq));
            }
            let Some(fut) = this.in_flight.as_mut() else {
                this.done = true;
                return Poll::Ready(None);
            };
            match fut.as_mut().poll(cx) {
                Poll::Pending => return Poll::Pending,
                Poll::Ready(Ok(page)) => {
                    this.in_flight = None;
                    this.next_after_seq = page.next_after_seq;
                    this.buffer.extend(page.events);
                    if this.buffer.is_empty() && this.next_after_seq.is_none() {
                        this.done = true;
                        return Poll::Ready(None);
                    }
                }
                Poll::Ready(Err(err)) => {
                    this.in_flight = None;
                    this.done = true;
                    return Poll::Ready(Some(Err(err)));
                }
            }
        }
    }
}

/// Lazy paginated `futures::Stream` yielding [`QuarantineRecord`] items in ascending
/// `(action_name, version, scope_key)` order.
pub struct QuarantinePageStream {
    backend: Arc<dyn PromiseServerHandleBackend>,
    query: QuarantineListQuery,
    buffer: VecDeque<QuarantineRecord>,
    next_cursor: Option<String>,
    remaining: Option<usize>,
    started: bool,
    done: bool,
    in_flight: Option<BoxFuture<'static, Result<QuarantinePage, PromiseServerError>>>,
}

impl Stream for QuarantinePageStream {
    type Item = Result<QuarantineRecord, PromiseServerError>;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = self.as_mut().get_mut();
        loop {
            if let Some(record) = this.buffer.pop_front() {
                if let Some(rem) = this.remaining.as_mut() {
                    *rem = rem.saturating_sub(1);
                    if *rem == 0 {
                        this.done = true;
                        this.buffer.clear();
                    }
                }
                return Poll::Ready(Some(Ok(record)));
            }
            if this.done {
                return Poll::Ready(None);
            }
            if this.in_flight.is_none() {
                if this.started && (this.next_cursor.is_none() || this.remaining == Some(0)) {
                    this.done = true;
                    return Poll::Ready(None);
                }
                this.started = true;
                let mut page_query = this.query.clone();
                page_query.cursor = this.next_cursor.take();
                page_query.limit = this.remaining;
                let backend = Arc::clone(&this.backend);
                this.in_flight = Some(backend.list_quarantines(page_query));
            }
            let Some(fut) = this.in_flight.as_mut() else {
                this.done = true;
                return Poll::Ready(None);
            };
            match fut.as_mut().poll(cx) {
                Poll::Pending => return Poll::Pending,
                Poll::Ready(Ok(page)) => {
                    this.in_flight = None;
                    this.next_cursor = page.next_cursor;
                    this.buffer.extend(page.records);
                    if this.buffer.is_empty() && this.next_cursor.is_none() {
                        this.done = true;
                        return Poll::Ready(None);
                    }
                }
                Poll::Ready(Err(err)) => {
                    this.in_flight = None;
                    this.done = true;
                    return Poll::Ready(Some(Err(err)));
                }
            }
        }
    }
}
