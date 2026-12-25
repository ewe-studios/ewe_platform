//! Deterministic performance rules, limits, and multi-platform reporting.

use std::fmt;

use serde::{Deserialize, Serialize};
use serde_json::json;

use crate::shared::{Finding, Severity};

/// Number of bytes in one mebibyte (MiB).
const BYTES_PER_MIB: f64 = 1_048_576.0;

/// Rule identifier for minimum frames per second (FPS).
pub const PERF_FPS_RULE: &str = "perf-fps";

/// Rule identifier for maximum frame time in milliseconds (ms).
pub const PERF_FRAME_TIME_RULE: &str = "perf-frame-time";

/// Rule identifier for maximum idle central processing unit (CPU) usage percentage.
pub const PERF_IDLE_CPU_RULE: &str = "perf-idle-cpu";

/// Rule identifier for resident set size (RSS) memory usage in mebibytes (MiB).
pub const PERF_RSS_MEMORY_RULE: &str = "perf-rss-memory";

/// Target platform that produced a performance sample.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum PerfPlatform {
    /// Native desktop host.
    Desktop,
    /// Web browser host.
    Web,
    /// Apple iOS host.
    Ios,
    /// Android host.
    Android,
}

impl PerfPlatform {
    /// Return the stable lowercase platform name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Desktop => "desktop",
            Self::Web => "web",
            Self::Ios => "ios",
            Self::Android => "android",
        }
    }
}

impl fmt::Display for PerfPlatform {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// Configurable thresholds for cross-platform performance evaluation.
///
/// Default values follow standard 60 hertz (Hz) display frame budgets and
/// interactive desktop and mobile resource targets.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct PerformanceLimits {
    /// Minimum acceptable frames per second (FPS). Default: `60.0` (60 Hz refresh target).
    pub min_fps: f64,
    /// Maximum acceptable frame render time in milliseconds (ms). Default: `16.6` (one 60 Hz frame).
    pub max_frame_ms: f64,
    /// Maximum acceptable idle CPU percentage. Default: `5.0`.
    pub max_idle_cpu_pct: f64,
    /// Hard RSS memory failure limit in MiB. Default: `100.0`.
    pub max_rss_mb: f64,
    /// Target RSS memory warning limit in MiB. Default: `50.0`.
    pub target_rss_mb: f64,
}

impl Default for PerformanceLimits {
    fn default() -> Self {
        Self {
            min_fps: 60.0,
            max_frame_ms: 16.6,
            max_idle_cpu_pct: 5.0,
            max_rss_mb: 100.0,
            target_rss_mb: 50.0,
        }
    }
}

impl PerformanceLimits {
    /// Set the minimum acceptable FPS limit.
    #[must_use]
    pub const fn with_min_fps(mut self, min_fps: f64) -> Self {
        self.min_fps = min_fps;
        self
    }

    /// Set the maximum acceptable frame time in ms.
    #[must_use]
    pub const fn with_max_frame_ms(mut self, max_frame_ms: f64) -> Self {
        self.max_frame_ms = max_frame_ms;
        self
    }

    /// Set the maximum acceptable idle CPU percentage.
    #[must_use]
    pub const fn with_max_idle_cpu_pct(mut self, max_idle_cpu_pct: f64) -> Self {
        self.max_idle_cpu_pct = max_idle_cpu_pct;
        self
    }

    /// Set the hard RSS memory failure limit in MiB.
    #[must_use]
    pub const fn with_max_rss_mb(mut self, max_rss_mb: f64) -> Self {
        self.max_rss_mb = max_rss_mb;
        self
    }

    /// Set the target RSS memory warning limit in MiB.
    #[must_use]
    pub const fn with_target_rss_mb(mut self, target_rss_mb: f64) -> Self {
        self.target_rss_mb = target_rss_mb;
        self
    }
}

/// Measured performance metrics for one user interface (UI) component on one platform.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct PerformanceSample {
    /// Stable component identifier.
    pub component_id: String,
    /// Platform where the measurement ran.
    pub platform: PerfPlatform,
    /// Measured frames per second.
    pub fps: f64,
    /// Measured frame render duration in ms.
    pub frame_time_ms: f64,
    /// Measured process CPU percentage during the sample window.
    pub cpu_pct: f64,
    /// Measured process RSS memory in bytes.
    pub rss_bytes: u64,
    /// Optional captured stack sample when a threshold fails.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stack_sample: Option<String>,
}

impl PerformanceSample {
    /// Convert the RSS byte count to MiB.
    #[must_use]
    #[allow(
        clippy::cast_precision_loss,
        reason = "RSS values in bytes fit safely in f64 precision for MiB reporting"
    )]
    pub fn rss_mb(&self) -> f64 {
        (self.rss_bytes as f64) / BYTES_PER_MIB
    }
}

/// Performance metric checked by the rule evaluator.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum PerfMetric {
    /// Frames per second.
    Fps,
    /// Frame time in ms.
    FrameTimeMs,
    /// Idle CPU usage percentage.
    CpuPct,
    /// RSS memory usage in MiB.
    RssMb,
}

impl PerfMetric {
    /// Return the stable rule identifier for this metric.
    #[must_use]
    pub const fn rule_id(self) -> &'static str {
        match self {
            Self::Fps => PERF_FPS_RULE,
            Self::FrameTimeMs => PERF_FRAME_TIME_RULE,
            Self::CpuPct => PERF_IDLE_CPU_RULE,
            Self::RssMb => PERF_RSS_MEMORY_RULE,
        }
    }
}

/// Overall evaluation status for one sample or report.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum PerfStatus {
    /// All measured metrics stay within configured limits.
    Pass,
    /// One or more soft target limits exceed the warning threshold.
    Warn,
    /// One or more hard failure limits exceed the error threshold.
    Fail,
}

/// One metric that violated its configured performance threshold.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct ExceededMetric {
    /// Metric that exceeded its threshold.
    pub metric: PerfMetric,
    /// Observed metric value.
    pub observed: f64,
    /// Configured threshold value.
    pub threshold: f64,
    /// Severity of the violation.
    pub severity: Severity,
    /// Plain-language description of the violation.
    pub message: String,
}

/// Deterministic evaluation verdict for one performance sample.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct PerfVerdict {
    /// Component identifier from the sample.
    pub component_id: String,
    /// Platform from the sample.
    pub platform: PerfPlatform,
    /// Overall pass, warn, or fail status.
    pub status: PerfStatus,
    /// List of metrics that exceeded their thresholds.
    pub exceeded: Vec<ExceededMetric>,
    /// Structured findings compatible with the inspection rule model.
    pub findings: Vec<Finding>,
    /// Optional captured stack sample attached to the verdict.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stack_sample: Option<String>,
}

impl PerfVerdict {
    /// Return `true` when all metrics pass.
    #[must_use]
    pub const fn is_pass(&self) -> bool {
        matches!(self.status, PerfStatus::Pass)
    }

    /// Return `true` when only warning thresholds are exceeded.
    #[must_use]
    pub const fn is_warn(&self) -> bool {
        matches!(self.status, PerfStatus::Warn)
    }

    /// Return `true` when at least one hard threshold fails.
    #[must_use]
    pub const fn is_fail(&self) -> bool {
        matches!(self.status, PerfStatus::Fail)
    }

    /// Return `true` when CPU, frame time, or FPS exceeded its failure limit.
    #[must_use]
    pub fn tripped_compute_threshold(&self) -> bool {
        self.exceeded.iter().any(|entry| {
            matches!(
                entry.metric,
                PerfMetric::Fps | PerfMetric::FrameTimeMs | PerfMetric::CpuPct
            )
        })
    }
}

/// Evaluate one performance sample against explicit configurable limits.
#[must_use]
pub fn evaluate_performance(
    sample: &PerformanceSample,
    limits: &PerformanceLimits,
) -> PerfVerdict {
    let mut exceeded = Vec::new();
    let mut findings = Vec::new();
    let target_identity = format!("{}:{}", sample.platform.as_str(), sample.component_id);

    evaluate_compute_metrics(
        &mut exceeded,
        &mut findings,
        sample,
        limits,
        &target_identity,
    );
    evaluate_rss_metric(
        &mut exceeded,
        &mut findings,
        sample,
        limits,
        &target_identity,
    );

    let status = if exceeded
        .iter()
        .any(|entry| entry.severity == Severity::Error)
    {
        PerfStatus::Fail
    } else if exceeded
        .iter()
        .any(|entry| entry.severity == Severity::Warning)
    {
        PerfStatus::Warn
    } else {
        PerfStatus::Pass
    };

    PerfVerdict {
        component_id: sample.component_id.clone(),
        platform: sample.platform,
        status,
        exceeded,
        findings,
        stack_sample: sample.stack_sample.clone(),
    }
}

fn evaluate_compute_metrics(
    exceeded: &mut Vec<ExceededMetric>,
    findings: &mut Vec<Finding>,
    sample: &PerformanceSample,
    limits: &PerformanceLimits,
    target_identity: &str,
) {
    if !sample.fps.is_finite() || sample.fps < limits.min_fps {
        let message = format!(
            "Component {} on {} measured {:.2} FPS below the {:.2} FPS limit.",
            sample.component_id,
            sample.platform.as_str(),
            sample.fps,
            limits.min_fps,
        );
        push_violation(
            exceeded,
            findings,
            sample,
            target_identity,
            PerfMetric::Fps,
            sample.fps,
            limits.min_fps,
            Severity::Error,
            message,
        );
    }

    if !sample.frame_time_ms.is_finite() || sample.frame_time_ms > limits.max_frame_ms {
        let message = format!(
            "Component {} on {} took {:.2} ms per frame above the {:.2} ms limit.",
            sample.component_id,
            sample.platform.as_str(),
            sample.frame_time_ms,
            limits.max_frame_ms,
        );
        push_violation(
            exceeded,
            findings,
            sample,
            target_identity,
            PerfMetric::FrameTimeMs,
            sample.frame_time_ms,
            limits.max_frame_ms,
            Severity::Error,
            message,
        );
    }

    if !sample.cpu_pct.is_finite() || sample.cpu_pct > limits.max_idle_cpu_pct {
        let message = format!(
            "Component {} on {} used {:.2}% CPU above the {:.2}% idle limit.",
            sample.component_id,
            sample.platform.as_str(),
            sample.cpu_pct,
            limits.max_idle_cpu_pct,
        );
        push_violation(
            exceeded,
            findings,
            sample,
            target_identity,
            PerfMetric::CpuPct,
            sample.cpu_pct,
            limits.max_idle_cpu_pct,
            Severity::Error,
            message,
        );
    }
}

fn evaluate_rss_metric(
    exceeded: &mut Vec<ExceededMetric>,
    findings: &mut Vec<Finding>,
    sample: &PerformanceSample,
    limits: &PerformanceLimits,
    target_identity: &str,
) {
    let rss_mb = sample.rss_mb();
    if !rss_mb.is_finite() || rss_mb > limits.max_rss_mb {
        let message = format!(
            "Component {} on {} used {:.2} MiB RSS above the {:.2} MiB hard limit.",
            sample.component_id,
            sample.platform.as_str(),
            rss_mb,
            limits.max_rss_mb,
        );
        push_violation(
            exceeded,
            findings,
            sample,
            target_identity,
            PerfMetric::RssMb,
            rss_mb,
            limits.max_rss_mb,
            Severity::Error,
            message,
        );
    } else if rss_mb > limits.target_rss_mb {
        let message = format!(
            "Component {} on {} used {:.2} MiB RSS above the {:.2} MiB target.",
            sample.component_id,
            sample.platform.as_str(),
            rss_mb,
            limits.target_rss_mb,
        );
        push_violation(
            exceeded,
            findings,
            sample,
            target_identity,
            PerfMetric::RssMb,
            rss_mb,
            limits.target_rss_mb,
            Severity::Warning,
            message,
        );
    }
}

#[allow(
    clippy::too_many_arguments,
    reason = "Helper keeps violation recording uniform across all four performance rules"
)]
fn push_violation(
    exceeded: &mut Vec<ExceededMetric>,
    findings: &mut Vec<Finding>,
    sample: &PerformanceSample,
    target_identity: &str,
    metric: PerfMetric,
    observed: f64,
    threshold: f64,
    severity: Severity,
    message: String,
) {
    let snippet = match metric {
        PerfMetric::Fps | PerfMetric::FrameTimeMs | PerfMetric::CpuPct => {
            sample.stack_sample.clone()
        }
        PerfMetric::RssMb => None,
    };
    findings.push(Finding {
        check: metric.rule_id().into(),
        severity,
        message: message.clone(),
        selector: Some(sample.component_id.clone()),
        target_identity: target_identity.into(),
        file: None,
        line: 0,
        snippet,
        values: json!({
            "componentId": sample.component_id,
            "platform": sample.platform.as_str(),
            "metric": metric,
            "observed": observed,
            "threshold": threshold,
        }),
        advisory: false,
    });
    exceeded.push(ExceededMetric {
        metric,
        observed,
        threshold,
        severity,
        message,
    });
}

/// Per-platform verdict counts inside an aggregated performance report.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct PlatformPerfSummary {
    /// Platform covered by this summary.
    pub platform: PerfPlatform,
    /// Total evaluated samples for this platform.
    pub total: usize,
    /// Number of samples that passed.
    pub passed: usize,
    /// Number of samples that triggered warnings only.
    pub warned: usize,
    /// Number of samples that failed.
    pub failed: usize,
}

/// Aggregated cross-platform performance evaluation report.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct PerfReport {
    /// Limits used to evaluate every sample in the report.
    pub limits: PerformanceLimits,
    /// Worst status across all evaluated samples.
    pub overall_status: PerfStatus,
    /// Individual component verdicts in ingestion order.
    pub verdicts: Vec<PerfVerdict>,
    /// Per-platform pass, warn, and fail totals.
    pub platform_summaries: Vec<PlatformPerfSummary>,
}

impl PerfReport {
    /// Return all verdicts with a warning or failure status.
    #[must_use]
    pub fn offending_verdicts(&self) -> Vec<&PerfVerdict> {
        self.verdicts
            .iter()
            .filter(|verdict| !verdict.is_pass())
            .collect()
    }

    /// Return all verdicts with a failure status.
    #[must_use]
    pub fn failing_verdicts(&self) -> Vec<&PerfVerdict> {
        self.verdicts
            .iter()
            .filter(|verdict| verdict.is_fail())
            .collect()
    }

    /// Render a deterministic text summary of platform totals, offending components, and stack samples.
    #[must_use]
    pub fn render_summary(&self) -> String {
        use std::fmt::Write as _;

        let mut output = String::new();
        let _ = writeln!(output, "Performance Report: {:?}", self.overall_status);
        for summary in &self.platform_summaries {
            let _ = writeln!(
                output,
                "- {}: {} total ({} pass, {} warn, {} fail)",
                summary.platform.as_str(),
                summary.total,
                summary.passed,
                summary.warned,
                summary.failed,
            );
        }

        let offending = self.offending_verdicts();
        if offending.is_empty() {
            let _ = writeln!(output, "Offending components: none");
        } else {
            let _ = writeln!(output, "Offending components:");
            for verdict in offending {
                let _ = writeln!(
                    output,
                    "* [{}] {} ({:?})",
                    verdict.platform.as_str(),
                    verdict.component_id,
                    verdict.status,
                );
                for item in &verdict.exceeded {
                    let _ = writeln!(output, "  - {}", item.message);
                }
                if let Some(stack) = &verdict.stack_sample {
                    let _ = writeln!(output, "  - stack_sample: {stack}");
                }
            }
        }
        output
    }

    /// Serialize the report to pretty JavaScript Object Notation (JSON).
    ///
    /// # Errors
    ///
    /// Returns an error if serialization fails.
    pub fn to_json_pretty(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }
}

/// Collector that ingests performance samples across platforms and builds a report.
#[derive(Clone, Debug, Default)]
pub struct PerfCollector {
    limits: PerformanceLimits,
    samples: Vec<PerformanceSample>,
}

impl PerfCollector {
    /// Create a collector with explicit performance limits.
    #[must_use]
    pub const fn new(limits: PerformanceLimits) -> Self {
        Self {
            limits,
            samples: Vec::new(),
        }
    }

    /// Create a collector with default performance limits.
    #[must_use]
    pub fn with_default_limits() -> Self {
        Self::new(PerformanceLimits::default())
    }

    /// Return the configured limits for this collector.
    #[must_use]
    pub const fn limits(&self) -> &PerformanceLimits {
        &self.limits
    }

    /// Return all recorded samples in ingestion order.
    #[must_use]
    pub fn samples(&self) -> &[PerformanceSample] {
        &self.samples
    }

    /// Ingest one performance sample.
    pub fn record(&mut self, sample: PerformanceSample) {
        self.samples.push(sample);
    }

    /// Ingest a sequence of performance samples.
    pub fn record_all<I>(&mut self, samples: I)
    where
        I: IntoIterator<Item = PerformanceSample>,
    {
        self.samples.extend(samples);
    }

    /// Evaluate every recorded sample and produce an aggregated report.
    #[must_use]
    pub fn evaluate(&self) -> PerfReport {
        let verdicts: Vec<PerfVerdict> = self
            .samples
            .iter()
            .map(|sample| evaluate_performance(sample, &self.limits))
            .collect();

        let mut overall_status = PerfStatus::Pass;
        let platforms = [
            PerfPlatform::Desktop,
            PerfPlatform::Web,
            PerfPlatform::Ios,
            PerfPlatform::Android,
        ];
        let mut platform_summaries = Vec::new();

        for platform in platforms {
            let mut total = 0usize;
            let mut passed = 0usize;
            let mut warned = 0usize;
            let mut failed = 0usize;

            for verdict in verdicts.iter().filter(|entry| entry.platform == platform) {
                total += 1;
                match verdict.status {
                    PerfStatus::Pass => passed += 1,
                    PerfStatus::Warn => {
                        warned += 1;
                        if overall_status == PerfStatus::Pass {
                            overall_status = PerfStatus::Warn;
                        }
                    }
                    PerfStatus::Fail => {
                        failed += 1;
                        overall_status = PerfStatus::Fail;
                    }
                }
            }

            if total > 0 {
                platform_summaries.push(PlatformPerfSummary {
                    platform,
                    total,
                    passed,
                    warned,
                    failed,
                });
            }
        }

        PerfReport {
            limits: self.limits,
            overall_status,
            verdicts,
            platform_summaries,
        }
    }
}
