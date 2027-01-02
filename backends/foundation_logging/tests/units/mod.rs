//! Unit and property-based tests for `foundation_logging`.

use foundation_logging::{MetricsConfig, MetricsRegistry, TraceContext, TraceContextError};
use proptest::prelude::*;

use crate::infra::seeded_ctx;

proptest! {
    #[test]
    fn traceparent_roundtrips_for_all_valid_ids(
        trace_id in any::<[u8; 16]>().prop_filter("non-zero trace_id", |b| b.iter().any(|&x| x != 0)),
        span_id in any::<[u8; 8]>().prop_filter("non-zero span_id", |b| b.iter().any(|&x| x != 0)),
        trace_flags in any::<u8>(),
    ) {
        let ctx = TraceContext {
            trace_id,
            span_id,
            trace_flags,
            tracestate: None,
            baggage: None,
        };
        let encoded = ctx.format_traceparent();
        let decoded = TraceContext::parse_traceparent(&encoded).expect("formatted traceparent parses");
        prop_assert_eq!(decoded, ctx);
    }

    #[test]
    fn counter_accumulates_monotonically(deltas in prop::collection::vec(0u64..10_000, 1..32)) {
        let registry = MetricsRegistry::new();
        let mut expected = 0u64;
        for delta in deltas {
            expected = expected.saturating_add(delta);
            registry.counter("events", &[("kind", "prop")], delta);
        }
        let snap = registry.snapshot();
        prop_assert_eq!(snap.counter("events", &[("kind", "prop")]), Some(expected));
    }
}

#[test]
fn traceparent_rejects_uppercase_hex_and_bad_flags() {
    assert!(matches!(
        TraceContext::parse_traceparent("00-4BF92F3577B34DA6A3CE929D0E0E4736-00f067aa0ba902b7-01"),
        Err(TraceContextError::InvalidTraceId)
    ));
    assert!(matches!(
        TraceContext::parse_traceparent("00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-zz"),
        Err(TraceContextError::InvalidFlags)
    ));
    assert!(matches!(
        TraceContext::parse_traceparent(
            "00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01-extra"
        ),
        Err(TraceContextError::InvalidFormat(_))
    ));
}

#[test]
fn trace_context_stores_and_reads_from_ctx() {
    let ctx = seeded_ctx(77);
    assert!(TraceContext::from_ctx(&ctx).is_none());

    let root = TraceContext::new_root(&ctx).with_sampled(false);
    assert!(!root.is_sampled());
    root.clone().store_in_ctx(&ctx);

    let loaded = TraceContext::from_ctx(&ctx).expect("stored trace context");
    assert_eq!(*loaded, root);
}

#[test]
fn metrics_registry_respects_series_and_sample_caps() {
    let config = MetricsConfig::default()
        .with_max_series(2)
        .with_max_histogram_samples(3);
    let registry = MetricsRegistry::with_config(config);

    registry.counter("c1", &[], 1);
    registry.counter("c2", &[], 2);
    registry.counter("c3", &[], 3); // exceeds max_series

    for i in 0..10 {
        registry.observe_histogram("h1", f64::from(i));
    }

    let snap = registry.snapshot();
    assert_eq!(snap.counters.len(), 2);
    assert_eq!(snap.counter("c3", &[]), None);

    let hist = snap.histogram("h1", &[]).expect("histogram present");
    assert_eq!(hist.count, 10);
    assert_eq!(hist.values.len(), 3);
    assert_eq!(hist.min, 0.0);
    assert_eq!(hist.max, 9.0);

    registry.reset();
    let empty = registry.snapshot();
    assert_eq!(empty.counters, Vec::new());
    assert_eq!(empty.gauges, Vec::new());
    assert_eq!(empty.histograms, Vec::new());
}
