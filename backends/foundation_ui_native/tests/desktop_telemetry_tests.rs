//! Verify desktop telemetry instrumentation, process metrics, and stack-sample capture.

use std::collections::VecDeque;
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Mutex,
};
use std::time::Duration;

use foundation_inspect::perf::{PerfMetric, PerfPlatform, PerfStatus};
use foundation_ui_native::desktop::telemetry::{
    DesktopTelemetryConfig, DesktopTelemetryRecorder, MetricsClock, OsProcessMetricsReader,
    ProcessMetricsError, ProcessMetricsReader, ProcessMetricsSnapshot, StackSampleConfig,
    StackSampler, TelemetryError,
};

const MIB: u64 = 1_048_576;

struct SequenceClock {
    ticks: Mutex<VecDeque<Duration>>,
}

impl SequenceClock {
    fn new(ticks: impl IntoIterator<Item = Duration>) -> Self {
        Self {
            ticks: Mutex::new(ticks.into_iter().collect()),
        }
    }
}

impl MetricsClock for SequenceClock {
    fn now_monotonic(&self) -> Duration {
        self.ticks
            .lock()
            .expect("Lock sequence clock")
            .pop_front()
            .expect("Clock tick available")
    }
}

struct SequenceMetricsReader {
    snapshots: Mutex<VecDeque<ProcessMetricsSnapshot>>,
}

impl SequenceMetricsReader {
    fn new(snapshots: impl IntoIterator<Item = ProcessMetricsSnapshot>) -> Self {
        Self {
            snapshots: Mutex::new(snapshots.into_iter().collect()),
        }
    }
}

impl ProcessMetricsReader for SequenceMetricsReader {
    fn read_metrics(&self) -> Result<ProcessMetricsSnapshot, ProcessMetricsError> {
        self.snapshots
            .lock()
            .expect("Lock sequence metrics reader")
            .pop_front()
            .ok_or_else(|| ProcessMetricsError::ReadFailed {
                detail: "No scripted snapshot remaining".into(),
            })
    }
}

struct MockStackSampler {
    calls: AtomicUsize,
    sample_output: String,
}

impl MockStackSampler {
    fn new(sample_output: &str) -> Self {
        Self {
            calls: AtomicUsize::new(0),
            sample_output: sample_output.to_owned(),
        }
    }

    fn call_count(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}

impl StackSampler for &MockStackSampler {
    fn capture_stack_sample(
        &self,
        _pid: u32,
        _config: &StackSampleConfig,
    ) -> Result<String, TelemetryError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        Ok(self.sample_output.clone())
    }
}

#[test]
fn desktop_telemetry_healthy_frame_passes_without_stack_capture() {
    let clock = SequenceClock::new([Duration::from_millis(100), Duration::from_millis(108)]);
    let reader = SequenceMetricsReader::new([
        ProcessMetricsSnapshot {
            rss_bytes: 32 * MIB,
            cpu_time: Duration::from_micros(1_000),
        },
        ProcessMetricsSnapshot {
            rss_bytes: 34 * MIB,
            cpu_time: Duration::from_micros(1_100),
        },
    ]);
    let sampler = MockStackSampler::new("unexpected stack sample");
    let recorder = DesktopTelemetryRecorder::new(
        clock,
        reader,
        &sampler,
        DesktopTelemetryConfig::default(),
        4242,
    );

    let (value, verdict) = recorder
        .measure_and_evaluate("button-submit", || 7usize)
        .expect("Measure healthy desktop component");

    assert_eq!(value, 7);
    assert_eq!(verdict.platform, PerfPlatform::Desktop);
    assert_eq!(verdict.status, PerfStatus::Pass);
    assert_eq!(verdict.exceeded.len(), 0);
    assert!(verdict.stack_sample.is_none());
    assert_eq!(sampler.call_count(), 0);
}

#[test]
fn desktop_telemetry_threshold_violation_triggers_stack_capture_and_fails_verdict() {
    let clock = SequenceClock::new([Duration::from_millis(1_000), Duration::from_millis(1_040)]);
    let reader = SequenceMetricsReader::new([
        ProcessMetricsSnapshot {
            rss_bytes: 40 * MIB,
            cpu_time: Duration::from_millis(100),
        },
        ProcessMetricsSnapshot {
            rss_bytes: 44 * MIB,
            cpu_time: Duration::from_millis(120),
        },
    ]);
    let sampler = MockStackSampler::new("Call graph: desktop_host::render -> layout_table");
    let recorder = DesktopTelemetryRecorder::new(
        clock,
        reader,
        &sampler,
        DesktopTelemetryConfig::default(),
        9001,
    );

    let (rendered_nodes, verdict) = recorder
        .measure_and_evaluate("data-table-heavy", || 128usize)
        .expect("Measure slow desktop component");

    assert_eq!(rendered_nodes, 128);
    assert_eq!(sampler.call_count(), 1);
    assert_eq!(verdict.status, PerfStatus::Fail);
    assert_eq!(
        verdict.stack_sample.as_deref(),
        Some("Call graph: desktop_host::render -> layout_table")
    );
    assert!(verdict
        .exceeded
        .iter()
        .any(|entry| entry.metric == PerfMetric::Fps));
    assert!(verdict
        .exceeded
        .iter()
        .any(|entry| entry.metric == PerfMetric::FrameTimeMs));
    assert!(verdict
        .exceeded
        .iter()
        .any(|entry| entry.metric == PerfMetric::CpuPct));
}

#[test]
fn desktop_telemetry_os_process_metrics_reader_reports_live_rss() {
    let snapshot = OsProcessMetricsReader
        .read_metrics()
        .expect("Read live process RSS and CPU time");
    assert!(snapshot.rss_bytes > 0);
}
