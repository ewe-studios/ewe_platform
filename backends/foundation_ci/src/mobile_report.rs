//! `JUnit` Extensible Markup Language (XML), Hypertext Markup Language (HTML),
//! and bounded failure bundle writers for mobile Continuous Integration (CI) runs.

use crate::mobile_test::{MobileRunReport, StepReport};
use foundation_tasks::TaskError;
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fmt::Write as _,
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

/// Optional Phase 3 diagnostic artifact paths attached to a failure bundle.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct FailureArtifacts {
    /// Path to a bounded Portable Network Graphics (PNG) failure screenshot, when captured.
    pub screenshot_path: Option<PathBuf>,
    /// Path to a serialized mobile control tree snapshot, when captured.
    pub control_tree_path: Option<PathBuf>,
    /// Path to a crash or Application Not Responding (ANR) summary, when captured.
    pub crash_summary_path: Option<PathBuf>,
    /// Path to an on-failure video recording, when enabled and captured.
    pub video_path: Option<PathBuf>,
}

/// Structured failure bundle written under `--artifacts-dir` for each failed step.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FailureBundle {
    /// Target mobile platform (`android` or `ios`).
    pub platform: String,
    /// Target device serial or simulator identifier that ran the step.
    pub device: String,
    /// Suite name (`acceptance` or `visuals`).
    pub suite: String,
    /// Component name.
    pub component: String,
    /// Cargo test filter string.
    pub filter: String,
    /// Total execution attempts performed.
    pub attempts: u32,
    /// Final process exit code when available.
    pub exit_code: Option<i32>,
    /// Whether the final attempt timed out.
    pub timed_out: bool,
    /// Elapsed step duration in milliseconds.
    pub duration_ms: u64,
    /// Error summary for the failure.
    pub error: Option<String>,
    /// Bounded diagnostic output tail captured from the final failed attempt.
    pub diagnostic_tail: Vec<String>,
    /// Optional device-side diagnostic artifact paths.
    pub artifacts: FailureArtifacts,
}

/// Escape text for safe inclusion inside XML attribute values and element bodies.
#[must_use]
pub fn escape_xml(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

/// Escape text for safe inclusion inside HTML content.
#[must_use]
pub fn escape_html(input: &str) -> String {
    escape_xml(input)
}

/// Render a [`MobileRunReport`] as a standard `JUnit` XML document.
#[must_use]
pub fn render_junit_xml(report: &MobileRunReport) -> String {
    let total_tests = report.total_passed + report.total_failed;
    let total_ms: u64 = report
        .platforms
        .iter()
        .map(|platform| platform.total_duration_ms)
        .sum();
    let total_secs = Duration::from_millis(total_ms).as_secs_f64();

    let mut xml = String::new();
    xml.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    let _ = writeln!(
        xml,
        "<testsuites tests=\"{total_tests}\" failures=\"{}\" time=\"{total_secs:.3}\">",
        report.total_failed
    );

    for platform in &report.platforms {
        let suite_tests = platform.passed + platform.failed;
        let suite_secs = Duration::from_millis(platform.total_duration_ms).as_secs_f64();
        let suite_name = escape_xml(&format!("{} ({})", platform.platform, platform.device));
        let _ = writeln!(
            xml,
            "  <testsuite name=\"{suite_name}\" tests=\"{suite_tests}\" failures=\"{}\" time=\"{suite_secs:.3}\">",
            platform.failed
        );

        for step in &platform.steps {
            let classname = escape_xml(&format!("{}.{}", platform.platform, step.suite));
            let name = escape_xml(&step.component);
            let step_secs = Duration::from_millis(step.duration_ms).as_secs_f64();
            let device = escape_xml(step.device.as_deref().unwrap_or(&platform.device));
            let _ = writeln!(
                xml,
                "    <testcase classname=\"{classname}\" name=\"{name}\" time=\"{step_secs:.3}\">"
            );
            xml.push_str("      <properties>\n");
            let _ = writeln!(
                xml,
                "        <property name=\"device\" value=\"{device}\"/>"
            );
            let _ = writeln!(
                xml,
                "        <property name=\"attempts\" value=\"{}\"/>",
                step.attempts
            );
            let _ = writeln!(
                xml,
                "        <property name=\"filter\" value=\"{}\"/>",
                escape_xml(&step.filter)
            );
            xml.push_str("      </properties>\n");
            if !step.passed {
                let msg = escape_xml(step.error.as_deref().unwrap_or("mobile test step failed"));
                let body = escape_xml(&step.diagnostic_tail.join("\n"));
                if body.is_empty() {
                    let _ = writeln!(xml, "      <failure message=\"{msg}\"/>");
                } else {
                    let _ = writeln!(xml, "      <failure message=\"{msg}\">{body}</failure>");
                }
            }
            xml.push_str("    </testcase>\n");
        }
        xml.push_str("  </testsuite>\n");
    }

    xml.push_str("</testsuites>\n");
    xml
}

/// Write a `JUnit` XML report file to `path`, creating parent directories when needed.
///
/// # Errors
/// Returns an error when the directory or file cannot be written.
pub fn write_junit_report(path: &Path, report: &MobileRunReport) -> Result<(), TaskError> {
    write_text_file(path, &render_junit_xml(report), "JUnit XML report")
}

/// Render a [`MobileRunReport`] as a self-contained HTML summary document.
#[must_use]
pub fn render_html_report(report: &MobileRunReport) -> String {
    let total_tests = report.total_passed + report.total_failed;
    let total_ms: u64 = report
        .platforms
        .iter()
        .map(|platform| platform.total_duration_ms)
        .sum();
    let total_secs = Duration::from_millis(total_ms).as_secs_f64();

    let mut html = String::new();
    html.push_str("<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n");
    html.push_str("<meta charset=\"utf-8\">\n");
    html.push_str("<title>Mobile Test Run Report</title>\n");
    html.push_str(
        "<style>\
        body{font-family:system-ui,-apple-system,sans-serif;margin:24px;color:#111;background:#fafafa}\
        h1,h2{margin:0 0 12px}\
        .summary{display:flex;gap:16px;margin:16px 0 24px;flex-wrap:wrap}\
        .card{background:#fff;border:1px solid #ddd;border-radius:6px;padding:12px 16px;min-width:120px}\
        table{width:100%;border-collapse:collapse;background:#fff;margin-bottom:24px}\
        th,td{border:1px solid #ddd;padding:8px 10px;text-align:left;font-size:14px}\
        th{background:#f2f2f2}\
        .pass{color:#116329;font-weight:600}\
        .fail{color:#b42318;font-weight:600}\
        pre{background:#1e1e1e;color:#f5f5f5;padding:10px;border-radius:4px;overflow-x:auto;font-size:12px}\
        </style>\n",
    );
    html.push_str("</head>\n<body>\n<h1>Mobile Test Run Report</h1>\n");
    let _ = writeln!(
        html,
        "<div class=\"summary\">\
         <div class=\"card\"><strong>Total</strong><div>{total_tests}</div></div>\
         <div class=\"card\"><strong>Passed</strong><div class=\"pass\">{}</div></div>\
         <div class=\"card\"><strong>Failed</strong><div class=\"fail\">{}</div></div>\
         <div class=\"card\"><strong>Flaky Passed</strong><div>{}</div></div>\
         <div class=\"card\"><strong>Duration</strong><div>{total_secs:.2}s</div></div>\
         </div>",
        report.total_passed, report.total_failed, report.total_flaky_passed
    );

    for platform in &report.platforms {
        let heading = escape_html(&format!(
            "{} (device={}, profile={})",
            platform.platform, platform.device, platform.profile
        ));
        let _ = writeln!(html, "<h2>{heading}</h2>");
        html.push_str(
            "<table><thead><tr>\
             <th>Component</th><th>Suite</th><th>Device</th><th>Status</th>\
             <th>Attempts</th><th>Exit</th><th>Duration</th><th>Details</th>\
             </tr></thead><tbody>\n",
        );

        for step in &platform.steps {
            let status_class = if step.passed { "pass" } else { "fail" };
            let status_label = if step.passed {
                "PASS"
            } else if step.timed_out {
                "TIMEOUT"
            } else {
                "FAIL"
            };
            let exit_text = step
                .exit_code
                .map_or_else(|| "-".to_owned(), |code| code.to_string());
            let duration_secs = Duration::from_millis(step.duration_ms).as_secs_f64();
            let device = escape_html(step.device.as_deref().unwrap_or(&platform.device));
            let details = if step.passed {
                String::new()
            } else {
                let err_msg = escape_html(step.error.as_deref().unwrap_or("step failed"));
                if step.diagnostic_tail.is_empty() {
                    err_msg
                } else {
                    let tail = escape_html(&step.diagnostic_tail.join("\n"));
                    format!("<div>{err_msg}</div><pre>{tail}</pre>")
                }
            };
            let _ = writeln!(
                html,
                "<tr><td>{}</td><td>{}</td><td>{device}</td><td class=\"{status_class}\">{status_label}</td>\
                 <td>{}</td><td>{exit_text}</td><td>{duration_secs:.2}s</td><td>{details}</td></tr>",
                escape_html(&step.component),
                escape_html(&step.suite),
                step.attempts,
            );
        }
        html.push_str("</tbody></table>\n");
    }

    html.push_str("</body>\n</html>\n");
    html
}

/// Write a self-contained HTML report file to `path`, creating parent directories when needed.
///
/// # Errors
/// Returns an error when the directory or file cannot be written.
pub fn write_html_report(path: &Path, report: &MobileRunReport) -> Result<(), TaskError> {
    write_text_file(path, &render_html_report(report), "HTML report")
}

/// Write a bounded failure bundle (`failure.json` and `diagnostic_tail.txt`) for one failed step.
///
/// # Errors
/// Returns an error when the artifact directory or files cannot be written.
pub fn write_failure_bundle(
    artifacts_dir: &Path,
    platform: &str,
    default_device: &str,
    step: &StepReport,
) -> Result<PathBuf, TaskError> {
    let step_dir = artifacts_dir
        .join(sanitize_segment(platform))
        .join(sanitize_segment(&step.suite))
        .join(sanitize_segment(&step.component));
    fs::create_dir_all(&step_dir).map_err(|error| {
        TaskError::operation(format!(
            "Cannot create failure bundle directory {}: {error}",
            step_dir.display()
        ))
    })?;

    let artifacts = FailureArtifacts {
        screenshot_path: existing_file(&step_dir.join("failure.png")),
        control_tree_path: existing_file(&step_dir.join("control_tree.json")),
        crash_summary_path: existing_file(&step_dir.join("crash_summary.txt")),
        video_path: existing_file(&step_dir.join("recording.mp4")),
    };

    let bundle = FailureBundle {
        platform: platform.to_owned(),
        device: step
            .device
            .clone()
            .unwrap_or_else(|| default_device.to_owned()),
        suite: step.suite.clone(),
        component: step.component.clone(),
        filter: step.filter.clone(),
        attempts: step.attempts,
        exit_code: step.exit_code,
        timed_out: step.timed_out,
        duration_ms: step.duration_ms,
        error: step.error.clone(),
        diagnostic_tail: step.diagnostic_tail.clone(),
        artifacts,
    };

    let json_path = step_dir.join("failure.json");
    let json_payload = serde_json::to_string_pretty(&bundle).map_err(|error| {
        TaskError::operation(format!("Cannot serialize failure bundle: {error}"))
    })?;
    fs::write(&json_path, json_payload).map_err(|error| {
        TaskError::operation(format!(
            "Cannot write failure bundle {}: {error}",
            json_path.display()
        ))
    })?;

    let tail_path = step_dir.join("diagnostic_tail.txt");
    let tail_text = step.diagnostic_tail.join("\n");
    fs::write(&tail_path, tail_text).map_err(|error| {
        TaskError::operation(format!(
            "Cannot write diagnostic tail {}: {error}",
            tail_path.display()
        ))
    })?;

    Ok(json_path)
}

fn existing_file(path: &Path) -> Option<PathBuf> {
    path.is_file().then(|| path.to_path_buf())
}

fn sanitize_segment(raw: &str) -> String {
    raw.chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || matches!(ch, '-' | '_' | '.') {
                ch
            } else {
                '_'
            }
        })
        .collect()
}

fn write_text_file(path: &Path, content: &str, label: &str) -> Result<(), TaskError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| {
            TaskError::operation(format!(
                "Cannot create directory for {label} {}: {error}",
                parent.display()
            ))
        })?;
    }
    fs::write(path, content).map_err(|error| {
        TaskError::operation(format!("Cannot write {label} {}: {error}", path.display()))
    })
}

/// Summary latency statistics for a group of mobile test steps.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct StepLatency {
    /// Number of step observations included.
    pub count: usize,
    /// Arithmetic mean duration in milliseconds.
    pub mean_ms: u64,
    /// Median (50th percentile) duration in milliseconds.
    pub p50_ms: u64,
    /// 95th percentile duration in milliseconds.
    pub p95_ms: u64,
    /// Maximum observed duration in milliseconds.
    pub max_ms: u64,
}

/// Compute `count`, `mean_ms`, `p50_ms`, `p95_ms`, and `max_ms` from step durations.
#[must_use]
pub fn compute_step_latency(durations_ms: &[u64]) -> StepLatency {
    if durations_ms.is_empty() {
        return StepLatency {
            count: 0,
            mean_ms: 0,
            p50_ms: 0,
            p95_ms: 0,
            max_ms: 0,
        };
    }
    let mut sorted = durations_ms.to_vec();
    sorted.sort_unstable();
    let count = sorted.len();
    let sum: u128 = sorted.iter().map(|&v| u128::from(v)).sum();
    let mean_ms = u64::try_from(sum / (count as u128)).unwrap_or(u64::MAX);
    let p50_idx = (count - 1) / 2;
    let p95_idx = ((count - 1) * 95) / 100;
    let max_ms = sorted[count - 1];
    StepLatency {
        count,
        mean_ms,
        p50_ms: sorted[p50_idx],
        p95_ms: sorted[p95_idx],
        max_ms,
    }
}

/// Summarize step latencies per `"{platform}.{suite}"` key from a [`MobileRunReport`].
#[must_use]
pub fn summarize_report_latencies(report: &MobileRunReport) -> BTreeMap<String, StepLatency> {
    let mut grouped: BTreeMap<String, Vec<u64>> = BTreeMap::new();
    for platform in &report.platforms {
        for step in &platform.steps {
            let key = format!("{}.{}", platform.platform, step.suite);
            grouped.entry(key).or_default().push(step.duration_ms);
        }
    }
    grouped
        .into_iter()
        .map(|(key, values)| (key, compute_step_latency(&values)))
        .collect()
}

/// Dual-threshold configuration for [`evaluate_speedgate`].
///
/// A suite fails the speedgate only when BOTH the percentage regression AND
/// the absolute millisecond regression exceed their configured thresholds.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct SpeedgateConfig {
    /// Maximum allowed percentage increase over baseline `p50_ms` (default: `20.0`).
    pub max_regression_percent: f64,
    /// Maximum allowed absolute increase in milliseconds over baseline `p50_ms` (default: `500`).
    pub max_regression_ms: u64,
}

impl Default for SpeedgateConfig {
    fn default() -> Self {
        Self {
            max_regression_percent: 20.0,
            max_regression_ms: 500,
        }
    }
}

impl SpeedgateConfig {
    /// Override the maximum allowed percentage regression.
    #[must_use]
    pub const fn with_max_regression_percent(mut self, percent: f64) -> Self {
        self.max_regression_percent = percent;
        self
    }

    /// Override the maximum allowed absolute millisecond regression.
    #[must_use]
    pub const fn with_max_regression_ms(mut self, ms: u64) -> Self {
        self.max_regression_ms = ms;
        self
    }
}

/// One latency regression flagged by [`evaluate_speedgate`].
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SpeedgateRegression {
    /// Suite latency key (for example `"android.acceptance"`).
    pub key: String,
    /// Baseline median latency in milliseconds.
    pub baseline_p50_ms: u64,
    /// Current median latency in milliseconds.
    pub current_p50_ms: u64,
    /// Absolute increase in milliseconds.
    pub delta_ms: u64,
    /// Percentage increase relative to `baseline_p50_ms`.
    pub delta_percent: f64,
}

/// Compare current suite latencies against a committed JSON baseline.
///
/// Returns regressions where BOTH `delta_ms > config.max_regression_ms` and
/// `delta_percent > config.max_regression_percent`.
#[must_use]
#[allow(clippy::cast_precision_loss)]
pub fn evaluate_speedgate(
    baseline: &BTreeMap<String, StepLatency>,
    current: &BTreeMap<String, StepLatency>,
    config: &SpeedgateConfig,
) -> Vec<SpeedgateRegression> {
    let mut regressions = Vec::new();
    for (key, cur) in current {
        let Some(base) = baseline.get(key) else {
            continue;
        };
        if cur.p50_ms <= base.p50_ms {
            continue;
        }
        let delta_ms = cur.p50_ms.saturating_sub(base.p50_ms);
        if delta_ms <= config.max_regression_ms {
            continue;
        }
        let denom = base.p50_ms.max(1) as f64;
        let delta_percent = (delta_ms as f64) * 100.0 / denom;
        if delta_percent > config.max_regression_percent {
            regressions.push(SpeedgateRegression {
                key: key.clone(),
                baseline_p50_ms: base.p50_ms,
                current_p50_ms: cur.p50_ms,
                delta_ms,
                delta_percent,
            });
        }
    }
    regressions
}
