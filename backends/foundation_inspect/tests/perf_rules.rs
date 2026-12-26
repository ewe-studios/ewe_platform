//! Tests for deterministic performance rule evaluation and multi-platform reporting.

use foundation_inspect::perf::{
    evaluate_performance, PerfCollector, PerfMetric, PerfPlatform, PerfStatus, PerformanceLimits,
    PerformanceSample, PERF_FPS_RULE, PERF_FRAME_TIME_RULE, PERF_IDLE_CPU_RULE,
    PERF_RSS_MEMORY_RULE,
};
use foundation_inspect::shared::Severity;

const MIB: u64 = 1_048_576;

fn healthy_sample(component_id: &str, platform: PerfPlatform) -> PerformanceSample {
    PerformanceSample {
        component_id: component_id.into(),
        platform,
        fps: 60.0,
        frame_time_ms: 8.2,
        cpu_pct: 1.5,
        rss_bytes: 32 * MIB,
        stack_sample: None,
    }
}

#[test]
fn healthy_sample_passes_default_limits() {
    let sample = healthy_sample("button-primary", PerfPlatform::Desktop);
    let verdict = evaluate_performance(&sample, &PerformanceLimits::default());

    assert!(verdict.is_pass());
    assert_eq!(verdict.status, PerfStatus::Pass);
    assert_eq!(verdict.exceeded.len(), 0);
    assert_eq!(verdict.findings.len(), 0);
    assert!(!verdict.tripped_compute_threshold());
}

#[test]
fn rss_above_target_and_below_max_returns_warn() {
    let mut sample = healthy_sample("gallery-grid", PerfPlatform::Desktop);
    sample.rss_bytes = 72 * MIB;

    let verdict = evaluate_performance(&sample, &PerformanceLimits::default());
    assert!(verdict.is_warn());
    assert_eq!(verdict.status, PerfStatus::Warn);
    assert_eq!(verdict.exceeded.len(), 1);
    assert_eq!(verdict.exceeded[0].metric, PerfMetric::RssMb);
    assert_eq!(verdict.exceeded[0].severity, Severity::Warning);
    assert_eq!(verdict.findings.len(), 1);
    assert_eq!(verdict.findings[0].check, PERF_RSS_MEMORY_RULE);
    assert_eq!(verdict.findings[0].severity, Severity::Warning);
    assert!(!verdict.tripped_compute_threshold());
}

#[test]
fn fps_frame_time_cpu_and_rss_failures_produce_fail_verdict_and_findings() {
    let sample = PerformanceSample {
        component_id: "animated-carousel".into(),
        platform: PerfPlatform::Desktop,
        fps: 24.0,
        frame_time_ms: 41.7,
        cpu_pct: 38.5,
        rss_bytes: 128 * MIB,
        stack_sample: Some("Call graph: render_carousel -> paint_shadow".into()),
    };

    let verdict = evaluate_performance(&sample, &PerformanceLimits::default());
    assert!(verdict.is_fail());
    assert_eq!(verdict.status, PerfStatus::Fail);
    assert!(verdict.tripped_compute_threshold());
    assert_eq!(verdict.exceeded.len(), 4);
    assert_eq!(verdict.findings.len(), 4);
    assert_eq!(
        verdict.stack_sample.as_deref(),
        Some("Call graph: render_carousel -> paint_shadow")
    );

    let checks: Vec<&str> = verdict
        .findings
        .iter()
        .map(|item| item.check.as_str())
        .collect();
    assert_eq!(
        checks,
        vec![
            PERF_FPS_RULE,
            PERF_FRAME_TIME_RULE,
            PERF_IDLE_CPU_RULE,
            PERF_RSS_MEMORY_RULE,
        ]
    );
    assert_eq!(
        verdict.findings[0].snippet.as_deref(),
        Some("Call graph: render_carousel -> paint_shadow")
    );
    assert_eq!(verdict.findings[3].snippet, None);
}

#[test]
fn configurable_limits_override_defaults() {
    let sample = PerformanceSample {
        component_id: "settings-panel".into(),
        platform: PerfPlatform::Web,
        fps: 55.0,
        frame_time_ms: 18.0,
        cpu_pct: 8.0,
        rss_bytes: 110 * MIB,
        stack_sample: None,
    };

    let strict_verdict = evaluate_performance(&sample, &PerformanceLimits::default());
    assert!(strict_verdict.is_fail());

    let relaxed = PerformanceLimits::default()
        .with_min_fps(50.0)
        .with_max_frame_ms(20.0)
        .with_max_idle_cpu_pct(10.0)
        .with_target_rss_mb(120.0)
        .with_max_rss_mb(150.0);
    let relaxed_verdict = evaluate_performance(&sample, &relaxed);
    assert!(relaxed_verdict.is_pass());
}

#[test]
fn collector_aggregates_multi_platform_samples_and_renders_summary() {
    let mut collector = PerfCollector::with_default_limits();
    collector.record(healthy_sample("dialog-confirm", PerfPlatform::Desktop));
    collector.record(healthy_sample("input-search", PerfPlatform::Web));
    collector.record(PerformanceSample {
        component_id: "feed-list".into(),
        platform: PerfPlatform::Ios,
        fps: 60.0,
        frame_time_ms: 10.0,
        cpu_pct: 2.0,
        rss_bytes: 64 * MIB,
        stack_sample: None,
    });
    collector.record(PerformanceSample {
        component_id: "video-card".into(),
        platform: PerfPlatform::Android,
        fps: 30.0,
        frame_time_ms: 33.3,
        cpu_pct: 22.0,
        rss_bytes: 40 * MIB,
        stack_sample: Some("frame_decode -> draw_surface".into()),
    });

    let report = collector.evaluate();
    assert_eq!(report.overall_status, PerfStatus::Fail);
    assert_eq!(report.platform_summaries.len(), 4);
    assert_eq!(report.offending_verdicts().len(), 2);
    assert_eq!(report.failing_verdicts().len(), 1);

    let summary = report.render_summary();
    assert!(summary.contains("Performance Report: Fail"));
    assert!(summary.contains("desktop: 1 total (1 pass, 0 warn, 0 fail)"));
    assert!(summary.contains("web: 1 total (1 pass, 0 warn, 0 fail)"));
    assert!(summary.contains("ios: 1 total (0 pass, 1 warn, 0 fail)"));
    assert!(summary.contains("android: 1 total (0 pass, 0 warn, 1 fail)"));
    assert!(summary.contains("video-card"));
    assert!(summary.contains("frame_decode -> draw_surface"));

    let json_text = report
        .to_json_pretty()
        .expect("Serialize performance report to JSON");
    assert!(json_text.contains("\"overall_status\": \"fail\""));
}
