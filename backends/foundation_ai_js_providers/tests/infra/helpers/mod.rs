//! Stream collectors, teardown observers, redaction probes, and CLI store guards.

pub mod harness;

use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use base64::Engine as _;
use foundation_ai_js_providers::{
    DiagnosticLog, ExecutionChannel, ExecutionState, JsExecutionStream, JsProviderRuntime,
    ResourceSnapshot, StreamEvent, StructuredError,
};
use foundation_compact::Duration;

use crate::infra::utils::wait_until;

/// Collected output from draining one `JsExecutionStream` to end of stream.
#[derive(Debug, Clone)]
pub struct DrainedStream {
    /// Ordered events delivered before completion or terminal error.
    pub events: Vec<StreamEvent>,
    /// Terminal structured error when execution ended in failure, cancel, or timeout.
    pub terminal_error: Option<StructuredError>,
    /// Final execution state observed after draining.
    pub final_state: ExecutionState,
    /// Captured redacted diagnostic log.
    pub diagnostic_log: DiagnosticLog,
}

/// Drains every item from `stream` until end of stream (`None`).
pub async fn drain_stream(stream: &mut JsExecutionStream) -> DrainedStream {
    let mut events = Vec::new();
    let mut terminal_error = None;
    while let Some(item) = stream.next_event().await {
        match item {
            Ok(ev) => events.push(ev),
            Err(err) => {
                terminal_error = Some(err);
                break;
            }
        }
    }
    DrainedStream {
        events,
        terminal_error,
        final_state: stream.state(),
        diagnostic_log: stream.diagnostic_log(),
    }
}

/// Waits for `channel` and `runtime` to complete isolate reclamation and resource release.
pub async fn wait_for_teardown(
    channel: &Arc<ExecutionChannel>,
    runtime: &JsProviderRuntime,
    timeout: Duration,
) -> ResourceSnapshot {
    let _ = wait_until(timeout, || {
        let ch = channel.resource_snapshot();
        let rt = runtime.resource_snapshot();
        ch.isolate_reclaimed
            && ch.stream_closed
            && rt.active_executions == 0
            && rt.active_timers == 0
            && rt.open_network_handles == 0
    })
    .await;
    let ch = channel.resource_snapshot();
    let rt = runtime.resource_snapshot();
    ResourceSnapshot {
        active_executions: rt.active_executions,
        open_network_handles: rt.open_network_handles,
        active_timers: rt.active_timers,
        stream_closed: ch.stream_closed,
        isolate_reclaimed: ch.isolate_reclaimed,
    }
}

/// Builds raw, URL-encoded, Base64-encoded, and JSON-escaped forms of a secret string.
#[must_use]
pub fn encode_secret_variants(secret: &str) -> Vec<String> {
    let url_encoded = percent_encode_reserved(secret);
    let b64_std = base64::engine::general_purpose::STANDARD.encode(secret.as_bytes());
    let json_escaped = serde_json::to_string(secret)
        .ok()
        .and_then(|s| {
            s.strip_prefix('"')
                .and_then(|i| i.strip_suffix('"'))
                .map(str::to_string)
        })
        .unwrap_or_else(|| secret.to_string());
    vec![secret.to_string(), url_encoded, b64_std, json_escaped]
}

fn percent_encode_reserved(input: &str) -> String {
    let mut out = String::with_capacity(input.len() * 3);
    for byte in input.as_bytes() {
        let unreserved = byte.is_ascii_alphanumeric() || matches!(*byte, b'-' | b'_' | b'.' | b'~');
        if unreserved {
            out.push(char::from(*byte));
        } else {
            out.push('%');
            out.push(hex_upper(byte >> 4));
            out.push(hex_upper(byte & 0x0f));
        }
    }
    out
}

const fn hex_upper(nibble: u8) -> char {
    match nibble {
        0..=9 => (b'0' + nibble) as char,
        10..=15 => (b'A' + (nibble - 10)) as char,
        _ => '0',
    }
}

/// Returns every needle from `needles` that still appears inside `text`.
#[must_use]
pub fn find_leaked_values(text: &str, needles: &[String]) -> Vec<String> {
    needles
        .iter()
        .filter(|needle| !needle.is_empty() && text.contains(needle.as_str()))
        .cloned()
        .collect()
}

/// Temporary fake local Command Line Interface (CLI) credential file probe.
pub struct LocalCliStoreProbe {
    path: PathBuf,
    sentinel_content: String,
    reads_recorded: usize,
}

impl LocalCliStoreProbe {
    /// Creates an isolated temporary CLI credential file for one test.
    #[must_use]
    pub fn create(tag: &str, secret: &str) -> Self {
        let mut path = std::env::temp_dir();
        path.push(format!("ewe_js_provider_cli_probe_{tag}.json"));
        let sentinel_content = format!(r#"{{"cli_token":"{secret}"}}"#);
        let _ = fs::write(&path, &sentinel_content);
        Self {
            path,
            sentinel_content,
            reads_recorded: 0,
        }
    }

    /// Returns `true` when the temporary CLI credential store file exists on disk.
    #[must_use]
    pub fn exists(&self) -> bool {
        self.path.is_file()
    }

    /// Returns the number of runtime reads recorded against the local CLI store.
    #[must_use]
    pub fn reads_recorded(&self) -> usize {
        let unchanged = fs::read_to_string(&self.path).is_ok_and(|c| c == self.sentinel_content);
        if unchanged {
            self.reads_recorded
        } else {
            self.reads_recorded + 1
        }
    }
}

impl Drop for LocalCliStoreProbe {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}
