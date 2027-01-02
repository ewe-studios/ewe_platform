//! Context-scoped metrics registry with counters, gauges, and histograms.
//!
//! Store [`MetricsRegistry`] inside [`foundation_context::Ctx`] so parallel
//! deterministic simulation tests (DST) keep isolated metric state with zero
//! process-wide globals.

use std::collections::BTreeMap;
use std::sync::Arc;

use foundation_context::sync::RwLock;
use foundation_context::Ctx;
use serde::{Deserialize, Serialize};

/// Configuration limits for [`MetricsRegistry`].
///
/// Default series and sample limits follow Prometheus and OpenTelemetry SDK
/// bounded-cardinality defaults (1024 series per instrument type, 4096 samples
/// retained per histogram).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MetricsConfig {
    /// Maximum distinct `(name, labels)` series per instrument type.
    pub max_series: usize,
    /// Maximum retained raw sample values per histogram series.
    pub max_histogram_samples: usize,
}

impl Default for MetricsConfig {
    fn default() -> Self {
        Self {
            max_series: 1024,
            max_histogram_samples: 4096,
        }
    }
}

impl MetricsConfig {
    /// Set the maximum distinct series per instrument type.
    #[must_use]
    pub fn with_max_series(mut self, max_series: usize) -> Self {
        self.max_series = max_series;
        self
    }

    /// Set the maximum retained sample values per histogram series.
    #[must_use]
    pub fn with_max_histogram_samples(mut self, max_histogram_samples: usize) -> Self {
        self.max_histogram_samples = max_histogram_samples;
        self
    }
}

/// Deterministic ordered label map for one metric series.
pub type MetricLabels = BTreeMap<String, String>;

/// Unique key identifying one labeled metric series.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct MetricKey {
    /// Metric name.
    pub name: String,
    /// Sorted key-value labels.
    pub labels: MetricLabels,
}

impl MetricKey {
    /// Build a metric key from a name and label pairs.
    #[must_use]
    pub fn new(name: &str, labels: &[(&str, &str)]) -> Self {
        let mut map = BTreeMap::new();
        for &(k, v) in labels {
            map.insert(k.to_string(), v.to_string());
        }
        Self {
            name: name.to_string(),
            labels: map,
        }
    }
}

/// Point-in-time counter sample.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CounterSample {
    /// Series key.
    pub key: MetricKey,
    /// Cumulative counter value.
    pub value: u64,
}

/// Point-in-time gauge sample.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GaugeSample {
    /// Series key.
    pub key: MetricKey,
    /// Current gauge value.
    pub value: f64,
}

/// Point-in-time summary of a histogram series.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HistogramSnapshot {
    /// Total observation count.
    pub count: u64,
    /// Sum of all observed values.
    pub sum: f64,
    /// Minimum observed value.
    pub min: f64,
    /// Maximum observed value.
    pub max: f64,
    /// Bounded retained raw observations.
    pub values: Vec<f64>,
}

/// Point-in-time histogram sample.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HistogramSample {
    /// Series key.
    pub key: MetricKey,
    /// Histogram summary.
    pub histogram: HistogramSnapshot,
}

/// Exportable snapshot of all metrics in a [`MetricsRegistry`].
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MetricsSnapshot {
    /// Counter series values.
    pub counters: Vec<CounterSample>,
    /// Gauge series values.
    pub gauges: Vec<GaugeSample>,
    /// Histogram series summaries.
    pub histograms: Vec<HistogramSample>,
}

impl MetricsSnapshot {
    /// Look up a counter value by name and labels.
    #[must_use]
    pub fn counter(&self, name: &str, labels: &[(&str, &str)]) -> Option<u64> {
        let key = MetricKey::new(name, labels);
        self.counters
            .iter()
            .find(|sample| sample.key == key)
            .map(|sample| sample.value)
    }

    /// Look up a gauge value by name and labels.
    #[must_use]
    pub fn gauge(&self, name: &str, labels: &[(&str, &str)]) -> Option<f64> {
        let key = MetricKey::new(name, labels);
        self.gauges
            .iter()
            .find(|sample| sample.key == key)
            .map(|sample| sample.value)
    }

    /// Look up a histogram snapshot by name and labels.
    #[must_use]
    pub fn histogram(&self, name: &str, labels: &[(&str, &str)]) -> Option<&HistogramSnapshot> {
        let key = MetricKey::new(name, labels);
        self.histograms
            .iter()
            .find(|sample| sample.key == key)
            .map(|sample| &sample.histogram)
    }
}

#[derive(Default)]
struct RegistryState {
    counters: BTreeMap<MetricKey, u64>,
    gauges: BTreeMap<MetricKey, f64>,
    histograms: BTreeMap<MetricKey, HistogramSnapshot>,
}

/// In-memory metrics registry designed to live inside [`foundation_context::Ctx`].
pub struct MetricsRegistry {
    config: MetricsConfig,
    state: RwLock<RegistryState>,
}

impl Default for MetricsRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl core::fmt::Debug for MetricsRegistry {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("MetricsRegistry")
            .field("config", &self.config)
            .finish_non_exhaustive()
    }
}

impl MetricsRegistry {
    /// Create a registry with default [`MetricsConfig`] limits.
    #[must_use]
    pub fn new() -> Self {
        Self::with_config(MetricsConfig::default())
    }

    /// Create a registry with explicit [`MetricsConfig`] limits.
    #[must_use]
    pub fn with_config(config: MetricsConfig) -> Self {
        Self {
            config,
            state: RwLock::new(RegistryState::default()),
        }
    }

    /// Return the active [`MetricsConfig`].
    #[must_use]
    pub fn config(&self) -> MetricsConfig {
        self.config
    }

    /// Add `delta` to a labeled counter.
    ///
    /// # Panics
    ///
    /// Panics if the internal lock is poisoned.
    pub fn counter(&self, name: &str, labels: &[(&str, &str)], delta: u64) {
        let key = MetricKey::new(name, labels);
        let mut state = self.state.write().expect("MetricsRegistry lock poisoned");
        if let Some(current) = state.counters.get_mut(&key) {
            *current = current.saturating_add(delta);
        } else if state.counters.len() < self.config.max_series {
            state.counters.insert(key, delta);
        }
    }

    /// Add `delta` to an unlabeled counter.
    pub fn increment_counter(&self, name: &str, delta: u64) {
        self.counter(name, &[], delta);
    }

    /// Set the current value of a labeled gauge.
    ///
    /// # Panics
    ///
    /// Panics if the internal lock is poisoned.
    pub fn gauge(&self, name: &str, labels: &[(&str, &str)], value: f64) {
        let key = MetricKey::new(name, labels);
        let mut state = self.state.write().expect("MetricsRegistry lock poisoned");
        if state.gauges.contains_key(&key) || state.gauges.len() < self.config.max_series {
            state.gauges.insert(key, value);
        }
    }

    /// Set the current value of an unlabeled gauge.
    pub fn set_gauge(&self, name: &str, value: f64) {
        self.gauge(name, &[], value);
    }

    /// Record one observation in a labeled histogram.
    ///
    /// # Panics
    ///
    /// Panics if the internal lock is poisoned.
    pub fn histogram(&self, name: &str, labels: &[(&str, &str)], value: f64) {
        let key = MetricKey::new(name, labels);
        let mut state = self.state.write().expect("MetricsRegistry lock poisoned");
        if let Some(hist) = state.histograms.get_mut(&key) {
            hist.count = hist.count.saturating_add(1);
            hist.sum += value;
            if value < hist.min {
                hist.min = value;
            }
            if value > hist.max {
                hist.max = value;
            }
            if hist.values.len() < self.config.max_histogram_samples {
                hist.values.push(value);
            }
        } else if state.histograms.len() < self.config.max_series {
            let mut values = Vec::new();
            if self.config.max_histogram_samples > 0 {
                values.push(value);
            }
            state.histograms.insert(
                key,
                HistogramSnapshot {
                    count: 1,
                    sum: value,
                    min: value,
                    max: value,
                    values,
                },
            );
        }
    }

    /// Record one observation in an unlabeled histogram.
    pub fn observe_histogram(&self, name: &str, value: f64) {
        self.histogram(name, &[], value);
    }

    /// Export a point-in-time snapshot of all recorded metrics.
    ///
    /// # Panics
    ///
    /// Panics if the internal lock is poisoned.
    #[must_use]
    pub fn snapshot(&self) -> MetricsSnapshot {
        let state = self.state.read().expect("MetricsRegistry lock poisoned");
        MetricsSnapshot {
            counters: state
                .counters
                .iter()
                .map(|(key, &value)| CounterSample {
                    key: key.clone(),
                    value,
                })
                .collect(),
            gauges: state
                .gauges
                .iter()
                .map(|(key, &value)| GaugeSample {
                    key: key.clone(),
                    value,
                })
                .collect(),
            histograms: state
                .histograms
                .iter()
                .map(|(key, histogram)| HistogramSample {
                    key: key.clone(),
                    histogram: histogram.clone(),
                })
                .collect(),
        }
    }

    /// Clear all recorded metrics.
    ///
    /// # Panics
    ///
    /// Panics if the internal lock is poisoned.
    pub fn reset(&self) {
        let mut state = self.state.write().expect("MetricsRegistry lock poisoned");
        state.counters.clear();
        state.gauges.clear();
        state.histograms.clear();
    }

    /// Read the [`MetricsRegistry`] stored in `ctx`, if present.
    #[must_use]
    pub fn from_ctx(ctx: &Ctx) -> Option<Arc<Self>> {
        ctx.get::<Self>()
    }

    /// Return the [`MetricsRegistry`] stored in `ctx`, installing a new one when absent.
    #[must_use]
    pub fn get_or_install(ctx: &Ctx) -> Arc<Self> {
        ctx.get_or_insert(Self::new())
    }
}
