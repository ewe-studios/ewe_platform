//! In-memory segment-safe prefix router for [`PromiseServer`](crate::promises::PromiseServer) hooks.

use crate::promises::hooks::streams::DurableEventStreams;
use crate::promises::hooks::types::{HookError, HookSignal, HookSubscription};
use foundation_core::durable::streams::shared::StreamName;
use std::collections::BTreeMap;

/// Validates and normalizes a `PrefixStream` prefix according to `PromiseName` grammar.
///
/// Rejects empty prefixes, embedded whitespace, bare `"*"`, reserved `"task::*"` prefixes,
/// internal wildcards, and separator-only values.
///
/// # Errors
///
/// Returns [`HookError::InvalidSubscription`] when `raw` fails validation.
pub fn normalize_and_validate_prefix(raw: &str) -> Result<String, HookError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(HookError::InvalidSubscription(String::from(
            "prefix must not be empty",
        )));
    }
    if trimmed.chars().any(char::is_whitespace) {
        return Err(HookError::InvalidSubscription(String::from(
            "prefix must not contain whitespace",
        )));
    }

    let lowered = trimmed.to_lowercase();
    if lowered == "task::" || lowered.starts_with("task::") {
        return Err(HookError::InvalidSubscription(String::from(
            "prefix must not use the reserved task:: namespace",
        )));
    }

    let base = lowered.strip_suffix('*').unwrap_or(lowered.as_str());
    if base.is_empty() {
        return Err(HookError::InvalidSubscription(String::from(
            "root wildcard prefix is not allowed",
        )));
    }
    if base.contains('*') {
        return Err(HookError::InvalidSubscription(String::from(
            "prefix allows at most one trailing wildcard",
        )));
    }
    if base.chars().all(|ch| matches!(ch, '.' | ':' | '/')) {
        return Err(HookError::InvalidSubscription(String::from(
            "prefix must contain at least one name segment",
        )));
    }

    Ok(base.to_owned())
}

#[derive(Default, Debug)]
struct TrieNode {
    children: BTreeMap<u8, Self>,
    /// Targets whose normalized prefix ends with a segment separator (`.` or `::`).
    open_targets: Vec<StreamName>,
    /// Targets whose normalized prefix ends on a segment boundary (bare name).
    boundary_targets: Vec<StreamName>,
}

/// Byte-indexed prefix trie and subscriber registry for durable event streams.
#[derive(Debug)]
pub struct PrefixRouter {
    max_prefix_streams: usize,
    audit_subscribers: Vec<HookSignal>,
    quarantine_subscribers: Vec<HookSignal>,
    approval_requests_subscribers: Vec<HookSignal>,
    prefix_streams: BTreeMap<StreamName, String>,
    prefix_subscribers: BTreeMap<StreamName, Vec<HookSignal>>,
    root: TrieNode,
}

impl PrefixRouter {
    /// Creates an empty [`PrefixRouter`] bounded by `max_prefix_streams`.
    #[must_use]
    pub const fn new(max_prefix_streams: usize) -> Self {
        Self {
            max_prefix_streams,
            audit_subscribers: Vec::new(),
            quarantine_subscribers: Vec::new(),
            approval_requests_subscribers: Vec::new(),
            prefix_streams: BTreeMap::new(),
            prefix_subscribers: BTreeMap::new(),
            root: TrieNode {
                children: BTreeMap::new(),
                open_targets: Vec::new(),
                boundary_targets: Vec::new(),
            },
        }
    }

    /// Registers one [`HookSubscription`] for a [`ServerHook`](crate::promises::ServerHook).
    ///
    /// # Errors
    ///
    /// Returns [`HookError::InvalidSubscription`] when validation or prefix limits fail.
    pub fn register_server_hook_subscription(
        &mut self,
        subscription: &HookSubscription,
        signal: HookSignal,
    ) -> Result<(), HookError> {
        match subscription {
            HookSubscription::AuditStream => {
                self.audit_subscribers.push(signal);
                Ok(())
            }
            HookSubscription::QuarantineStream => {
                self.quarantine_subscribers.push(signal);
                Ok(())
            }
            HookSubscription::ApprovalRequestsStream => {
                self.approval_requests_subscribers.push(signal);
                Ok(())
            }
            HookSubscription::PrefixStream {
                stream_name,
                prefix,
            } => self.register_prefix_stream(stream_name.clone(), prefix, signal),
            HookSubscription::BackgroundOnly => Ok(()),
        }
    }

    /// Registers the single [`HookSubscription`] of a [`StreamEventHook`](crate::promises::StreamEventHook)
    /// and returns its target [`StreamName`].
    ///
    /// # Errors
    ///
    /// Returns [`HookError::InvalidSubscription`] for `BackgroundOnly` or invalid prefix settings.
    pub fn register_stream_hook_subscription(
        &mut self,
        subscription: &HookSubscription,
        signal: HookSignal,
    ) -> Result<StreamName, HookError> {
        match subscription {
            HookSubscription::AuditStream => {
                self.audit_subscribers.push(signal);
                Ok(DurableEventStreams::audit_stream_name())
            }
            HookSubscription::QuarantineStream => {
                self.quarantine_subscribers.push(signal);
                Ok(DurableEventStreams::quarantine_stream_name())
            }
            HookSubscription::ApprovalRequestsStream => {
                self.approval_requests_subscribers.push(signal);
                Ok(DurableEventStreams::approval_requests_stream_name())
            }
            HookSubscription::PrefixStream {
                stream_name,
                prefix,
            } => {
                self.register_prefix_stream(stream_name.clone(), prefix, signal)?;
                Ok(stream_name.clone())
            }
            HookSubscription::BackgroundOnly => Err(HookError::InvalidSubscription(String::from(
                "StreamEventHook cannot use BackgroundOnly subscription",
            ))),
        }
    }

    fn register_prefix_stream(
        &mut self,
        stream_name: StreamName,
        raw_prefix: &str,
        signal: HookSignal,
    ) -> Result<(), HookError> {
        if stream_name == DurableEventStreams::audit_stream_name()
            || stream_name == DurableEventStreams::quarantine_stream_name()
            || stream_name == DurableEventStreams::approval_requests_stream_name()
        {
            return Err(HookError::InvalidSubscription(format!(
                "prefix stream cannot reuse reserved stream name '{}'",
                stream_name.as_str()
            )));
        }

        let normalized = normalize_and_validate_prefix(raw_prefix)?;

        if let Some(existing_prefix) = self.prefix_streams.get(&stream_name) {
            if existing_prefix != &normalized {
                return Err(HookError::InvalidSubscription(format!(
                    "conflicting prefix '{}' for stream '{}' (already registered for '{}')",
                    normalized,
                    stream_name.as_str(),
                    existing_prefix
                )));
            }
            self.prefix_subscribers
                .entry(stream_name)
                .or_default()
                .push(signal);
            return Ok(());
        }

        if self.prefix_streams.len() >= self.max_prefix_streams {
            return Err(HookError::InvalidSubscription(format!(
                "prefix stream count exceeds configured limit of {}",
                self.max_prefix_streams
            )));
        }

        self.insert_trie(&normalized, stream_name.clone());
        self.prefix_streams.insert(stream_name.clone(), normalized);
        self.prefix_subscribers
            .entry(stream_name)
            .or_default()
            .push(signal);
        Ok(())
    }

    fn insert_trie(&mut self, normalized: &str, stream_name: StreamName) {
        let mut node = &mut self.root;
        for &byte in normalized.as_bytes() {
            node = node.children.entry(byte).or_default();
        }
        if normalized.ends_with('.') || normalized.ends_with("::") {
            node.open_targets.push(stream_name);
        } else {
            node.boundary_targets.push(stream_name);
        }
    }

    /// Returns `true` when at least one hook subscribes to `"audit"`.
    #[must_use]
    pub fn has_audit_subscribers(&self) -> bool {
        !self.audit_subscribers.is_empty()
    }

    /// Returns `true` when at least one hook subscribes to `"quarantine"`.
    #[must_use]
    pub fn has_quarantine_subscribers(&self) -> bool {
        !self.quarantine_subscribers.is_empty()
    }

    /// Returns `true` when at least one hook subscribes to `"approval-requests"`.
    #[must_use]
    pub fn has_approval_requests_subscribers(&self) -> bool {
        !self.approval_requests_subscribers.is_empty()
    }

    /// Returns `true` when at least one `PrefixStream` is registered.
    #[must_use]
    pub fn has_prefix_streams(&self) -> bool {
        !self.prefix_streams.is_empty()
    }

    /// Returns every distinct [`StreamName`] subscribed by at least one hook.
    #[must_use]
    pub fn subscribed_stream_names(&self) -> Vec<StreamName> {
        let mut names = Vec::new();
        if self.has_audit_subscribers() {
            names.push(DurableEventStreams::audit_stream_name());
        }
        if self.has_quarantine_subscribers() {
            names.push(DurableEventStreams::quarantine_stream_name());
        }
        if self.has_approval_requests_subscribers() {
            names.push(DurableEventStreams::approval_requests_stream_name());
        }
        names.extend(self.prefix_streams.keys().cloned());
        names
    }

    /// Returns all registered prefix [`StreamName`] targets matching `unique_name` in linear time.
    #[must_use]
    pub fn matching_streams(&self, unique_name: &str) -> Vec<StreamName> {
        if self.prefix_streams.is_empty() {
            return Vec::new();
        }
        let lowered = unique_name.to_lowercase();
        let bytes = lowered.as_bytes();
        let mut matches = Vec::new();
        let mut node = &self.root;

        for (idx, &byte) in bytes.iter().enumerate() {
            let Some(next) = node.children.get(&byte) else {
                break;
            };
            node = next;
            if !node.open_targets.is_empty() {
                matches.extend(node.open_targets.iter().cloned());
            }
            if !node.boundary_targets.is_empty() {
                let rest = &bytes[idx + 1..];
                if rest.is_empty() || rest.starts_with(b".") || rest.starts_with(b"::") {
                    matches.extend(node.boundary_targets.iter().cloned());
                }
            }
        }

        matches
    }

    /// Pushes a wake notification to every subscriber of `"audit"`.
    pub fn notify_audit(&self) {
        let name = DurableEventStreams::audit_stream_name();
        for signal in &self.audit_subscribers {
            signal.notify(name.clone());
        }
    }

    /// Pushes a wake notification to every subscriber of `"quarantine"`.
    pub fn notify_quarantine(&self) {
        let name = DurableEventStreams::quarantine_stream_name();
        for signal in &self.quarantine_subscribers {
            signal.notify(name.clone());
        }
    }

    /// Pushes a wake notification to every subscriber of `"approval-requests"`.
    pub fn notify_approval_requests(&self) {
        let name = DurableEventStreams::approval_requests_stream_name();
        for signal in &self.approval_requests_subscribers {
            signal.notify(name.clone());
        }
    }

    /// Pushes a wake notification to every subscriber of `stream_name`.
    pub fn notify_prefix(&self, stream_name: &StreamName) {
        if let Some(subscribers) = self.prefix_subscribers.get(stream_name) {
            for signal in subscribers {
                signal.notify(stream_name.clone());
            }
        }
    }
}
