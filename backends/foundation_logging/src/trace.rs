//! W3C Trace Context propagation (`traceparent`, `tracestate`, and `baggage`).
//!
//! `TraceContext` stores trace and span identifiers for one execution path.
//! Callers store it in [`foundation_context::Ctx`] so tasks and HTTP clients
//! share one trace without global state.

use std::sync::Arc;

use derive_more::{Display, Error};
use foundation_compact::rng::Rng;
use foundation_context::Ctx;
use serde::{Deserialize, Serialize};

/// Errors from parsing or creating a [`TraceContext`].
#[derive(Clone, Debug, PartialEq, Eq, Display, Error)]
pub enum TraceContextError {
    /// The `traceparent` header does not match the W3C format.
    #[display("invalid traceparent format: {_0}")]
    InvalidFormat(#[error(not(source))] String),
    /// The W3C version byte is not supported.
    #[display("unsupported traceparent version: {_0:#04x}")]
    UnsupportedVersion(#[error(not(source))] u8),
    /// The trace identifier is malformed or all zeros.
    #[display("invalid trace identifier")]
    InvalidTraceId,
    /// The span identifier is malformed or all zeros.
    #[display("invalid span identifier")]
    InvalidSpanId,
    /// The trace flags byte is malformed.
    #[display("invalid trace flags")]
    InvalidFlags,
    /// The context has no random number generator.
    #[display("the context has no random number generator")]
    MissingRng,
}

/// W3C Trace Context carried in [`Ctx`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TraceContext {
    /// 16-byte globally unique trace identifier.
    pub trace_id: [u8; 16],
    /// 8-byte span identifier for the active operation.
    pub span_id: [u8; 8],
    /// 8-bit W3C trace flags (`0x01` marks the trace as sampled).
    pub trace_flags: u8,
    /// Optional W3C `tracestate` header value.
    pub tracestate: Option<String>,
    /// Optional W3C `baggage` header value.
    pub baggage: Option<String>,
}

impl TraceContext {
    /// Parse a W3C `traceparent` header (`00-<32hex>-<16hex>-<2hex>`).
    ///
    /// # Errors
    ///
    /// Returns [`TraceContextError`] when the format, version, hex encoding,
    /// or non-zero identifier checks fail.
    pub fn parse_traceparent(header: &str) -> Result<Self, TraceContextError> {
        let trimmed = header.trim();
        let mut parts = trimmed.split('-');
        let version_str = parts
            .next()
            .ok_or_else(|| TraceContextError::InvalidFormat("missing version".to_string()))?;
        let trace_str = parts
            .next()
            .ok_or_else(|| TraceContextError::InvalidFormat("missing trace_id".to_string()))?;
        let span_str = parts
            .next()
            .ok_or_else(|| TraceContextError::InvalidFormat("missing span_id".to_string()))?;
        let flags_str = parts
            .next()
            .ok_or_else(|| TraceContextError::InvalidFormat("missing trace_flags".to_string()))?;
        if parts.next().is_some() {
            return Err(TraceContextError::InvalidFormat(
                "too many dash-separated fields".to_string(),
            ));
        }

        if version_str.len() != 2 {
            return Err(TraceContextError::InvalidFormat(
                "version must be 2 hex characters".to_string(),
            ));
        }
        let mut version = [0u8; 1];
        decode_lower_hex(version_str, &mut version).map_err(|()| {
            TraceContextError::InvalidFormat("version must be lowercase hex".to_string())
        })?;
        if version[0] != 0x00 {
            return Err(TraceContextError::UnsupportedVersion(version[0]));
        }

        if trace_str.len() != 32 {
            return Err(TraceContextError::InvalidTraceId);
        }
        let mut trace_id = [0u8; 16];
        decode_lower_hex(trace_str, &mut trace_id)
            .map_err(|()| TraceContextError::InvalidTraceId)?;
        if trace_id.iter().all(|&b| b == 0) {
            return Err(TraceContextError::InvalidTraceId);
        }

        if span_str.len() != 16 {
            return Err(TraceContextError::InvalidSpanId);
        }
        let mut span_id = [0u8; 8];
        decode_lower_hex(span_str, &mut span_id).map_err(|()| TraceContextError::InvalidSpanId)?;
        if span_id.iter().all(|&b| b == 0) {
            return Err(TraceContextError::InvalidSpanId);
        }

        if flags_str.len() != 2 {
            return Err(TraceContextError::InvalidFlags);
        }
        let mut flags = [0u8; 1];
        decode_lower_hex(flags_str, &mut flags).map_err(|()| TraceContextError::InvalidFlags)?;

        Ok(Self {
            trace_id,
            span_id,
            trace_flags: flags[0],
            tracestate: None,
            baggage: None,
        })
    }

    /// Format this context as a W3C `traceparent` header value.
    #[must_use]
    pub fn format_traceparent(&self) -> String {
        format!(
            "00-{}-{}-{:02x}",
            self.trace_id_hex(),
            self.span_id_hex(),
            self.trace_flags
        )
    }

    /// Return the 32-character lowercase hex trace identifier.
    #[must_use]
    pub fn trace_id_hex(&self) -> String {
        encode_lower_hex(&self.trace_id)
    }

    /// Return the 16-character lowercase hex span identifier.
    #[must_use]
    pub fn span_id_hex(&self) -> String {
        encode_lower_hex(&self.span_id)
    }

    /// Return true when the sampled flag bit (`0x01`) is set.
    #[must_use]
    pub fn is_sampled(&self) -> bool {
        (self.trace_flags & 0x01) != 0
    }

    /// Attach a W3C `tracestate` header value.
    #[must_use]
    pub fn with_tracestate(mut self, tracestate: impl Into<String>) -> Self {
        self.tracestate = Some(tracestate.into());
        self
    }

    /// Attach a W3C `baggage` header value.
    #[must_use]
    pub fn with_baggage(mut self, baggage: impl Into<String>) -> Self {
        self.baggage = Some(baggage.into());
        self
    }

    /// Set or clear the W3C sampled flag bit (`0x01`).
    #[must_use]
    pub fn with_sampled(mut self, sampled: bool) -> Self {
        if sampled {
            self.trace_flags |= 0x01;
        } else {
            self.trace_flags &= !0x01;
        }
        self
    }

    /// Create a new root trace context using the random source in `ctx`.
    ///
    /// # Panics
    ///
    /// Panics when `ctx` has no random number generator.
    #[must_use]
    pub fn new_root(ctx: &Ctx) -> Self {
        Self::try_new_root(ctx).expect("Ctx must provide an RNG for TraceContext::new_root")
    }

    /// Create a new root trace context using the random source in `ctx`.
    ///
    /// # Errors
    ///
    /// Returns [`TraceContextError::MissingRng`] when `ctx` has no RNG.
    pub fn try_new_root(ctx: &Ctx) -> Result<Self, TraceContextError> {
        let trace_id = next_nonzero_16(ctx)?;
        let span_id = next_nonzero_8(ctx)?;
        Ok(Self {
            trace_id,
            span_id,
            trace_flags: 0x01,
            tracestate: None,
            baggage: None,
        })
    }

    /// Derive a child span with the same trace identifier using `ctx` randomness.
    ///
    /// # Panics
    ///
    /// Panics when `ctx` has no random number generator.
    #[must_use]
    pub fn child_span(&self, ctx: &Ctx) -> Self {
        self.try_child_span(ctx)
            .expect("Ctx must provide an RNG for TraceContext::child_span")
    }

    /// Derive a child span with the same trace identifier using `ctx` randomness.
    ///
    /// # Errors
    ///
    /// Returns [`TraceContextError::MissingRng`] when `ctx` has no RNG.
    pub fn try_child_span(&self, ctx: &Ctx) -> Result<Self, TraceContextError> {
        let mut span_id = next_nonzero_8(ctx)?;
        if span_id == self.span_id {
            span_id = next_nonzero_8(ctx)?;
        }
        Ok(Self {
            trace_id: self.trace_id,
            span_id,
            trace_flags: self.trace_flags,
            tracestate: self.tracestate.clone(),
            baggage: self.baggage.clone(),
        })
    }

    /// Read the active [`TraceContext`] from `ctx`, if one is stored.
    #[must_use]
    pub fn from_ctx(ctx: &Ctx) -> Option<Arc<Self>> {
        ctx.get::<Self>()
    }

    /// Store this [`TraceContext`] in `ctx`.
    pub fn store_in_ctx(self, ctx: &Ctx) {
        ctx.store(self);
    }
}

fn next_nonzero_16(ctx: &Ctx) -> Result<[u8; 16], TraceContextError> {
    let rng = ctx.try_rng().ok_or(TraceContextError::MissingRng)?;
    let mut guard = rng.lock().map_err(|_| TraceContextError::MissingRng)?;
    loop {
        let hi = guard.next_u64().to_be_bytes();
        let lo = guard.next_u64().to_be_bytes();
        let mut out = [0u8; 16];
        out[..8].copy_from_slice(&hi);
        out[8..].copy_from_slice(&lo);
        if out.iter().any(|&b| b != 0) {
            return Ok(out);
        }
    }
}

fn next_nonzero_8(ctx: &Ctx) -> Result<[u8; 8], TraceContextError> {
    let rng = ctx.try_rng().ok_or(TraceContextError::MissingRng)?;
    let mut guard = rng.lock().map_err(|_| TraceContextError::MissingRng)?;
    loop {
        let out = guard.next_u64().to_be_bytes();
        if out.iter().any(|&b| b != 0) {
            return Ok(out);
        }
    }
}

fn encode_lower_hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for &byte in bytes {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0x0f) as usize] as char);
    }
    out
}

fn decode_lower_hex(input: &str, out: &mut [u8]) -> Result<(), ()> {
    let bytes = input.as_bytes();
    if bytes.len() != out.len() * 2 {
        return Err(());
    }
    for (idx, slot) in out.iter_mut().enumerate() {
        let hi = hex_nibble(bytes[idx * 2])?;
        let lo = hex_nibble(bytes[idx * 2 + 1])?;
        *slot = (hi << 4) | lo;
    }
    Ok(())
}

fn hex_nibble(byte: u8) -> Result<u8, ()> {
    match byte {
        b'0'..=b'9' => Ok(byte - b'0'),
        b'a'..=b'f' => Ok(byte - b'a' + 10),
        _ => Err(()),
    }
}
