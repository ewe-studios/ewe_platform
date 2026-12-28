//! Desktop component telemetry, process metrics, and stack-sample capture.

use std::time::Duration;

use derive_more::{Display, Error};
use foundation_context::{Clock, MonotonicClock};
#[cfg(any(feature = "visual-inspect", feature = "inspection-driver"))]
use foundation_inspect::perf::{
    PerfPlatform, PerfVerdict, PerformanceLimits, PerformanceSample, evaluate_performance,
};
use tracing::{debug, error, info, instrument, warn};

/// Default stack sample capture duration in seconds (s).
const DEFAULT_STACK_SAMPLE_DURATION_SECS: u32 = 1;

/// Default stack sample polling interval in milliseconds (ms).
const DEFAULT_STACK_SAMPLE_INTERVAL_MS: u32 = 10;

/// Default maximum stack sample output size in bytes (64 KiB).
const DEFAULT_STACK_SAMPLE_MAX_BYTES: usize = 65_536;

/// Default minimum frames per second (FPS) threshold.
const DEFAULT_MIN_FPS: f64 = 60.0;

/// Default maximum frame render duration in ms.
const DEFAULT_MAX_FRAME_MS: f64 = 16.6;

/// Default maximum idle central processing unit (CPU) percentage.
const DEFAULT_MAX_IDLE_CPU_PCT: f64 = 5.0;

/// Default hard resident set size (RSS) failure threshold in mebibytes (MiB).
const DEFAULT_MAX_RSS_MB: f64 = 100.0;

/// Default target RSS warning threshold in MiB.
const DEFAULT_TARGET_RSS_MB: f64 = 50.0;

/// Finite fallback FPS value reported when a measured frame completes in zero elapsed time.
const INSTANT_FRAME_FPS: f64 = 1_000.0;

/// Error returned when reading operating system process metrics fails.
#[derive(Clone, Debug, Display, Error, Eq, PartialEq)]
pub enum ProcessMetricsError {
    /// The operating system metric call failed.
    #[display("Process metrics read failed: {detail}")]
    ReadFailed { detail: String },
    /// The current platform does not support process metric reads.
    #[display("Process metrics are not supported on this platform")]
    Unsupported,
}

/// Error returned by desktop telemetry capture operations.
#[derive(Clone, Debug, Display, Error, Eq, PartialEq)]
pub enum TelemetryError {
    /// Reading process CPU or memory metrics failed.
    #[display("Process metrics error: {_0}")]
    Metrics(#[error(source)] ProcessMetricsError),
    /// Running the external stack sampler failed.
    #[display("Stack sample capture failed: {detail}")]
    StackSample { detail: String },
    /// No stack sampler is available for the current platform.
    #[display("Stack sampling is not supported on this platform: {detail}")]
    UnsupportedSampler { detail: String },
}

/// Snapshot of process RSS memory and cumulative CPU time.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ProcessMetricsSnapshot {
    /// Process resident set size in bytes.
    pub rss_bytes: u64,
    /// Cumulative user and system CPU time consumed by the process.
    pub cpu_time: Duration,
}

/// Injectable monotonic clock for deterministic frame duration measurements.
pub trait MetricsClock: Send + Sync {
    /// Return the current monotonic elapsed duration from an arbitrary epoch.
    fn now_monotonic(&self) -> Duration;
}

/// Host monotonic clock backed by `foundation_context::MonotonicClock`.
#[derive(Debug)]
pub struct SystemMetricsClock {
    clock: MonotonicClock,
}

impl SystemMetricsClock {
    /// Create a new monotonic clock anchored at the current instant.
    #[must_use]
    pub fn new() -> Self {
        Self {
            clock: MonotonicClock::default(),
        }
    }
}

impl Default for SystemMetricsClock {
    fn default() -> Self {
        Self::new()
    }
}

impl MetricsClock for SystemMetricsClock {
    fn now_monotonic(&self) -> Duration {
        self.clock.elapsed()
    }
}

/// Injectable reader for current-process RSS memory and CPU time.
pub trait ProcessMetricsReader: Send + Sync {
    /// Read the current process RSS memory and cumulative CPU time.
    ///
    /// # Errors
    ///
    /// Returns an error if the operating system rejects the query or is unsupported.
    fn read_metrics(&self) -> Result<ProcessMetricsSnapshot, ProcessMetricsError>;
}

/// Real operating system process metrics reader for macOS, Linux, and Windows.
#[derive(Clone, Copy, Debug, Default)]
pub struct OsProcessMetricsReader;

impl ProcessMetricsReader for OsProcessMetricsReader {
    fn read_metrics(&self) -> Result<ProcessMetricsSnapshot, ProcessMetricsError> {
        os_metrics::read_current_process_metrics()
    }
}

/// Configurable limits for stack-sample capture.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StackSampleConfig {
    /// Duration of the stack sample capture in seconds.
    pub duration_secs: u32,
    /// Sampling interval in ms.
    pub interval_ms: u32,
    /// Maximum number of bytes retained from the sampler output.
    pub max_output_bytes: usize,
}

impl Default for StackSampleConfig {
    fn default() -> Self {
        Self {
            duration_secs: DEFAULT_STACK_SAMPLE_DURATION_SECS,
            interval_ms: DEFAULT_STACK_SAMPLE_INTERVAL_MS,
            max_output_bytes: DEFAULT_STACK_SAMPLE_MAX_BYTES,
        }
    }
}

impl StackSampleConfig {
    /// Set the sample capture duration in seconds.
    #[must_use]
    pub const fn with_duration_secs(mut self, duration_secs: u32) -> Self {
        self.duration_secs = duration_secs;
        self
    }

    /// Set the sampling interval in ms.
    #[must_use]
    pub const fn with_interval_ms(mut self, interval_ms: u32) -> Self {
        self.interval_ms = interval_ms;
        self
    }

    /// Set the maximum retained output size in bytes.
    #[must_use]
    pub const fn with_max_output_bytes(mut self, max_output_bytes: usize) -> Self {
        self.max_output_bytes = max_output_bytes;
        self
    }
}

/// Injectable stack sampler triggered when a component exceeds compute thresholds.
pub trait StackSampler: Send + Sync {
    /// Capture a stack sample for the given process identifier (PID).
    ///
    /// # Errors
    ///
    /// Returns an error when the sampler cannot attach or is unsupported.
    fn capture_stack_sample(
        &self,
        pid: u32,
        config: &StackSampleConfig,
    ) -> Result<String, TelemetryError>;
}

/// Stack sampler backed by the macOS `/usr/bin/sample` command.
#[derive(Clone, Copy, Debug, Default)]
pub struct MacOsStackSampler;

impl StackSampler for MacOsStackSampler {
    #[cfg(target_os = "macos")]
    #[instrument(
        name = "desktop.stack_sample.capture",
        skip(self),
        fields(
            pid,
            duration_secs = config.duration_secs,
            interval_ms = config.interval_ms,
        )
    )]
    fn capture_stack_sample(
        &self,
        pid: u32,
        config: &StackSampleConfig,
    ) -> Result<String, TelemetryError> {
        debug!("Starting macOS stack sample capture");
        let output = std::process::Command::new("/usr/bin/sample")
            .arg(pid.to_string())
            .arg(config.duration_secs.to_string())
            .arg(config.interval_ms.to_string())
            .output()
            .map_err(|err| {
                error!(error = %err, "Failed to run /usr/bin/sample");
                TelemetryError::StackSample {
                    detail: err.to_string(),
                }
            })?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            error!(
                status = %output.status,
                stderr = %stderr.trim(),
                "macOS stack sampler exited with failure status",
            );
            return Err(TelemetryError::StackSample {
                detail: format!("sample exited with {}: {}", output.status, stderr.trim()),
            });
        }

        let raw = if output.stdout.is_empty() {
            String::from_utf8_lossy(&output.stderr).into_owned()
        } else {
            String::from_utf8_lossy(&output.stdout).into_owned()
        };
        let sample = truncate_utf8(&raw, config.max_output_bytes);
        info!(captured_bytes = sample.len(), "Captured macOS stack sample");
        Ok(sample)
    }

    #[cfg(not(target_os = "macos"))]
    #[instrument(
        name = "desktop.stack_sample.capture",
        skip(self, _config),
        fields(pid)
    )]
    fn capture_stack_sample(
        &self,
        pid: u32,
        _config: &StackSampleConfig,
    ) -> Result<String, TelemetryError> {
        let _ = pid;
        warn!("macOS stack sampler is unavailable on this platform");
        Err(TelemetryError::UnsupportedSampler {
            detail: "macOS /usr/bin/sample is only available on macOS".into(),
        })
    }
}

/// Configuration for desktop component telemetry and stack-sample capture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DesktopTelemetryConfig {
    /// Minimum acceptable FPS before triggering diagnostics.
    pub min_fps: f64,
    /// Maximum acceptable frame render duration in ms before triggering diagnostics.
    pub max_frame_ms: f64,
    /// Maximum acceptable idle CPU percentage before triggering diagnostics.
    pub max_idle_cpu_pct: f64,
    /// Hard RSS memory limit in MiB.
    pub max_rss_mb: f64,
    /// Target RSS memory warning limit in MiB.
    pub target_rss_mb: f64,
    /// Capture settings passed to the stack sampler.
    pub stack_sample: StackSampleConfig,
}

impl Default for DesktopTelemetryConfig {
    fn default() -> Self {
        Self {
            min_fps: DEFAULT_MIN_FPS,
            max_frame_ms: DEFAULT_MAX_FRAME_MS,
            max_idle_cpu_pct: DEFAULT_MAX_IDLE_CPU_PCT,
            max_rss_mb: DEFAULT_MAX_RSS_MB,
            target_rss_mb: DEFAULT_TARGET_RSS_MB,
            stack_sample: StackSampleConfig::default(),
        }
    }
}

impl DesktopTelemetryConfig {
    /// Set the minimum acceptable FPS threshold.
    #[must_use]
    pub const fn with_min_fps(mut self, min_fps: f64) -> Self {
        self.min_fps = min_fps;
        self
    }

    /// Set the maximum acceptable frame duration in ms.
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

    /// Set the hard RSS memory limit in MiB.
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

    /// Set the stack-sample capture configuration.
    #[must_use]
    pub const fn with_stack_sample(mut self, stack_sample: StackSampleConfig) -> Self {
        self.stack_sample = stack_sample;
        self
    }

    /// Build a telemetry configuration from `foundation_inspect` performance limits.
    #[cfg(any(feature = "visual-inspect", feature = "inspection-driver"))]
    #[must_use]
    pub fn from_performance_limits(limits: PerformanceLimits) -> Self {
        Self {
            min_fps: limits.min_fps,
            max_frame_ms: limits.max_frame_ms,
            max_idle_cpu_pct: limits.max_idle_cpu_pct,
            max_rss_mb: limits.max_rss_mb,
            target_rss_mb: limits.target_rss_mb,
            stack_sample: StackSampleConfig::default(),
        }
    }

    /// Export these thresholds as `foundation_inspect::perf::PerformanceLimits`.
    #[cfg(any(feature = "visual-inspect", feature = "inspection-driver"))]
    #[must_use]
    pub const fn performance_limits(&self) -> PerformanceLimits {
        PerformanceLimits {
            min_fps: self.min_fps,
            max_frame_ms: self.max_frame_ms,
            max_idle_cpu_pct: self.max_idle_cpu_pct,
            max_rss_mb: self.max_rss_mb,
            target_rss_mb: self.target_rss_mb,
        }
    }
}

/// Measured desktop component render metrics and optional stack sample.
#[derive(Clone, Debug, PartialEq)]
pub struct FrameMeasurement {
    /// Stable component identifier.
    pub component_id: String,
    /// Measured wall-clock render duration in ms.
    pub elapsed_ms: f64,
    /// Computed frames per second for this measurement.
    pub fps: f64,
    /// Computed process CPU utilization percentage during this measurement.
    pub cpu_pct: f64,
    /// Observed process RSS memory in bytes at frame end.
    pub rss_bytes: u64,
    /// Captured stack sample when a compute threshold tripped.
    pub stack_sample: Option<String>,
}

impl FrameMeasurement {
    /// Convert this desktop measurement into a `foundation_inspect` performance sample.
    #[cfg(any(feature = "visual-inspect", feature = "inspection-driver"))]
    #[must_use]
    pub fn to_performance_sample(&self) -> PerformanceSample {
        PerformanceSample {
            component_id: self.component_id.clone(),
            platform: PerfPlatform::Desktop,
            fps: self.fps,
            frame_time_ms: self.elapsed_ms,
            cpu_pct: self.cpu_pct,
            rss_bytes: self.rss_bytes,
            stack_sample: self.stack_sample.clone(),
        }
    }
}

/// Recorder that wraps component render work in `tracing` spans and captures diagnostics.
#[derive(Debug)]
pub struct DesktopTelemetryRecorder<C, M, S> {
    clock: C,
    metrics: M,
    sampler: S,
    config: DesktopTelemetryConfig,
    pid: u32,
}

impl DesktopTelemetryRecorder<SystemMetricsClock, OsProcessMetricsReader, MacOsStackSampler> {
    /// Create a recorder backed by the host monotonic clock, OS metrics reader, and macOS sampler.
    #[must_use]
    pub fn host(config: DesktopTelemetryConfig) -> Self {
        Self::new(
            SystemMetricsClock::new(),
            OsProcessMetricsReader,
            MacOsStackSampler,
            config,
            std::process::id(),
        )
    }
}

impl<C, M, S> DesktopTelemetryRecorder<C, M, S>
where
    C: MetricsClock,
    M: ProcessMetricsReader,
    S: StackSampler,
{
    /// Create a recorder with injectable clock, process metrics reader, and stack sampler.
    #[must_use]
    pub const fn new(
        clock: C,
        metrics: M,
        sampler: S,
        config: DesktopTelemetryConfig,
        pid: u32,
    ) -> Self {
        Self {
            clock,
            metrics,
            sampler,
            config,
            pid,
        }
    }

    /// Return the active telemetry configuration.
    #[must_use]
    pub const fn config(&self) -> &DesktopTelemetryConfig {
        &self.config
    }

    /// Measure one component render pass inside an instrumented `tracing` span.
    ///
    /// When FPS, frame time, or CPU percentage exceeds the configured limits, this method
    /// invokes the stack sampler and logs structured warning or error events.
    ///
    /// # Errors
    ///
    /// Returns an error if reading process metrics fails.
    #[instrument(
        name = "desktop.component.frame",
        skip(self, render),
        fields(component_id = %component_id, pid = self.pid)
    )]
    pub fn measure_component<F, R>(
        &self,
        component_id: &str,
        render: F,
    ) -> Result<(R, FrameMeasurement), TelemetryError>
    where
        F: FnOnce() -> R,
    {
        let start_time = self.clock.now_monotonic();
        let start_metrics = self.metrics.read_metrics().map_err(|err| {
            error!(error = %err, "Failed to read start process metrics");
            TelemetryError::Metrics(err)
        })?;
        debug!(
            start_rss_bytes = start_metrics.rss_bytes,
            "Starting desktop component frame measurement",
        );

        let result = render();

        let end_time = self.clock.now_monotonic();
        let end_metrics = self.metrics.read_metrics().map_err(|err| {
            error!(error = %err, "Failed to read end process metrics");
            TelemetryError::Metrics(err)
        })?;

        let elapsed = end_time.saturating_sub(start_time);
        let elapsed_secs = elapsed.as_secs_f64();
        let elapsed_ms = elapsed_secs * 1_000.0;
        let fps = if elapsed_ms > 0.0 {
            1_000.0 / elapsed_ms
        } else {
            INSTANT_FRAME_FPS.max(self.config.min_fps)
        };

        let cpu_delta = end_metrics.cpu_time.saturating_sub(start_metrics.cpu_time);
        let cpu_pct = if elapsed_secs > 0.0 {
            (cpu_delta.as_secs_f64() / elapsed_secs) * 100.0
        } else {
            0.0
        };

        let tripped_compute = elapsed_ms > self.config.max_frame_ms
            || fps < self.config.min_fps
            || cpu_pct > self.config.max_idle_cpu_pct;

        let stack_sample = if tripped_compute {
            match self
                .sampler
                .capture_stack_sample(self.pid, &self.config.stack_sample)
            {
                Ok(sample) => {
                    warn!(
                        elapsed_ms,
                        fps,
                        cpu_pct,
                        rss_bytes = end_metrics.rss_bytes,
                        stack_sample_bytes = sample.len(),
                        "Desktop component exceeded performance threshold and captured stack sample",
                    );
                    Some(sample)
                }
                Err(err) => {
                    error!(
                        elapsed_ms,
                        fps,
                        cpu_pct,
                        rss_bytes = end_metrics.rss_bytes,
                        sampler_error = %err,
                        "Desktop component exceeded performance threshold and stack sample capture failed",
                    );
                    None
                }
            }
        } else {
            debug!(
                elapsed_ms,
                fps,
                cpu_pct,
                rss_bytes = end_metrics.rss_bytes,
                "Recorded healthy desktop component frame",
            );
            None
        };

        let measurement = FrameMeasurement {
            component_id: component_id.to_owned(),
            elapsed_ms,
            fps,
            cpu_pct,
            rss_bytes: end_metrics.rss_bytes,
            stack_sample,
        };
        Ok((result, measurement))
    }

    /// Measure one component render pass and evaluate it against `foundation_inspect::perf`.
    ///
    /// # Errors
    ///
    /// Returns an error if reading process metrics fails.
    #[cfg(any(feature = "visual-inspect", feature = "inspection-driver"))]
    #[instrument(
        name = "desktop.component.evaluate",
        skip(self, render),
        fields(component_id = %component_id, pid = self.pid)
    )]
    pub fn measure_and_evaluate<F, R>(
        &self,
        component_id: &str,
        render: F,
    ) -> Result<(R, PerfVerdict), TelemetryError>
    where
        F: FnOnce() -> R,
    {
        let (result, measurement) = self.measure_component(component_id, render)?;
        let sample = measurement.to_performance_sample();
        let limits = self.config.performance_limits();
        let verdict = evaluate_performance(&sample, &limits);
        info!(
            status = ?verdict.status,
            exceeded_count = verdict.exceeded.len(),
            "Evaluated desktop component performance verdict",
        );
        Ok((result, verdict))
    }
}

#[cfg(target_os = "macos")]
fn truncate_utf8(text: &str, max_bytes: usize) -> String {
    if text.len() <= max_bytes {
        return text.to_owned();
    }
    let mut end = max_bytes;
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    text[..end].to_owned()
}

mod os_metrics {
    use super::{ProcessMetricsError, ProcessMetricsSnapshot};

    #[cfg(target_os = "macos")]
    #[allow(
        unsafe_code,
        reason = "macOS process RSS and CPU time require Darwin libSystem C ABI calls"
    )]
    pub(super) fn read_current_process_metrics()
    -> Result<ProcessMetricsSnapshot, ProcessMetricsError> {
        use std::mem::{MaybeUninit, size_of};
        use std::time::Duration;

        const RUSAGE_SELF: i32 = 0;
        const MACH_TASK_BASIC_INFO: u32 = 20;
        const KERN_SUCCESS: i32 = 0;

        #[repr(C)]
        struct TimeVal {
            tv_sec: i64,
            tv_usec: i32,
            _pad: i32,
        }

        #[repr(C)]
        struct Rusage {
            utime: TimeVal,
            stime: TimeVal,
            maxrss: i64,
            ixrss: i64,
            idrss: i64,
            isrss: i64,
            minflt: i64,
            majflt: i64,
            nswap: i64,
            inblock: i64,
            oublock: i64,
            msgsnd: i64,
            msgrcv: i64,
            nsignals: i64,
            nvcsw: i64,
            nivcsw: i64,
        }

        #[repr(C)]
        struct MachTimeValue {
            seconds: u32,
            microseconds: i32,
        }

        #[repr(C)]
        struct MachTaskBasicInfo {
            virtual_size: u64,
            resident_size: u64,
            resident_size_max: u64,
            user_time: MachTimeValue,
            system_time: MachTimeValue,
            policy: i32,
            suspend_count: i32,
        }

        unsafe extern "C" {
            fn getrusage(who: i32, usage: *mut Rusage) -> i32;
            fn mach_task_self() -> u32;
            fn task_info(
                target_task: u32,
                flavor: u32,
                task_info_out: *mut i32,
                task_info_out_cnt: *mut u32,
            ) -> i32;
        }

        fn timeval_to_duration(tv: &TimeVal) -> Duration {
            let secs = u64::try_from(tv.tv_sec).unwrap_or(0);
            let micros = u32::try_from(tv.tv_usec).unwrap_or(0);
            Duration::new(secs, micros.saturating_mul(1_000))
        }

        let mut usage = MaybeUninit::<Rusage>::zeroed();
        // SAFETY: `usage` points to a valid writable `Rusage` buffer matching Darwin ABI.
        let rusage_rc = unsafe { getrusage(RUSAGE_SELF, usage.as_mut_ptr()) };
        if rusage_rc != 0 {
            return Err(ProcessMetricsError::ReadFailed {
                detail: format!("getrusage returned {rusage_rc}"),
            });
        }
        // SAFETY: `getrusage` returned 0 and initialized `usage`.
        let usage = unsafe { usage.assume_init() };

        let user_cpu = timeval_to_duration(&usage.utime);
        let sys_cpu = timeval_to_duration(&usage.stime);
        let cpu_time = user_cpu.saturating_add(sys_cpu);

        let mut basic_info = MaybeUninit::<MachTaskBasicInfo>::zeroed();
        let mut count =
            u32::try_from(size_of::<MachTaskBasicInfo>() / size_of::<u32>()).unwrap_or(0);
        // SAFETY: `mach_task_self` returns the current task port and `basic_info` matches `MACH_TASK_BASIC_INFO`.
        let task_rc = unsafe {
            task_info(
                mach_task_self(),
                MACH_TASK_BASIC_INFO,
                basic_info.as_mut_ptr().cast::<i32>(),
                &raw mut count,
            )
        };

        let rss_bytes = if task_rc == KERN_SUCCESS {
            // SAFETY: `task_info` returned `KERN_SUCCESS` and initialized `basic_info`.
            unsafe { basic_info.assume_init() }.resident_size
        } else {
            u64::try_from(usage.maxrss).unwrap_or(0)
        };

        Ok(ProcessMetricsSnapshot {
            rss_bytes,
            cpu_time,
        })
    }

    #[cfg(target_os = "linux")]
    #[allow(
        unsafe_code,
        reason = "Linux sysconf(_SC_CLK_TCK) converts /proc/self/stat ticks to seconds"
    )]
    pub(super) fn read_current_process_metrics()
    -> Result<ProcessMetricsSnapshot, ProcessMetricsError> {
        use std::fs;
        use std::time::Duration;

        const SC_CLK_TCK: i32 = 2;

        unsafe extern "C" {
            fn sysconf(name: i32) -> i64;
        }

        let status = fs::read_to_string("/proc/self/status").map_err(|error| {
            ProcessMetricsError::ReadFailed {
                detail: format!("read /proc/self/status: {error}"),
            }
        })?;
        let rss_kib = status
            .lines()
            .find_map(|line| {
                let rest = line.strip_prefix("VmRSS:")?;
                rest.split_whitespace().next()?.parse::<u64>().ok()
            })
            .ok_or_else(|| ProcessMetricsError::ReadFailed {
                detail: "VmRSS missing from /proc/self/status".into(),
            })?;
        let rss_bytes = rss_kib.saturating_mul(1_024);

        let stat = fs::read_to_string("/proc/self/stat").map_err(|error| {
            ProcessMetricsError::ReadFailed {
                detail: format!("read /proc/self/stat: {error}"),
            }
        })?;
        let after_comm = stat.rsplit_once(')').map(|(_, rest)| rest).ok_or_else(|| {
            ProcessMetricsError::ReadFailed {
                detail: "malformed /proc/self/stat".into(),
            }
        })?;
        let fields: Vec<&str> = after_comm.split_whitespace().collect();
        let utime = fields
            .get(11)
            .and_then(|value| value.parse::<u64>().ok())
            .ok_or_else(|| ProcessMetricsError::ReadFailed {
                detail: "utime missing from /proc/self/stat".into(),
            })?;
        let stime = fields
            .get(12)
            .and_then(|value| value.parse::<u64>().ok())
            .ok_or_else(|| ProcessMetricsError::ReadFailed {
                detail: "stime missing from /proc/self/stat".into(),
            })?;

        // SAFETY: `sysconf(_SC_CLK_TCK)` is a thread-safe POSIX query with no pointer arguments.
        let ticks_per_sec_raw = unsafe { sysconf(SC_CLK_TCK) };
        let ticks_per_sec = u64::try_from(ticks_per_sec_raw)
            .ok()
            .filter(|v| *v > 0)
            .unwrap_or(100);
        let total_ticks = utime.saturating_add(stime);
        let nanos =
            u128::from(total_ticks).saturating_mul(1_000_000_000) / u128::from(ticks_per_sec);
        let cpu_time = Duration::from_nanos(u64::try_from(nanos).unwrap_or(u64::MAX));

        Ok(ProcessMetricsSnapshot {
            rss_bytes,
            cpu_time,
        })
    }

    #[cfg(target_os = "windows")]
    #[allow(
        unsafe_code,
        reason = "Windows process RSS and CPU time require kernel32 Win32 API calls"
    )]
    pub(super) fn read_current_process_metrics()
    -> Result<ProcessMetricsSnapshot, ProcessMetricsError> {
        use std::ffi::c_void;
        use std::mem::{MaybeUninit, size_of};
        use std::time::Duration;

        #[repr(C)]
        struct FileTime {
            low_date_time: u32,
            high_date_time: u32,
        }

        #[repr(C)]
        struct ProcessMemoryCounters {
            cb: u32,
            page_fault_count: u32,
            peak_working_set_size: usize,
            working_set_size: usize,
            quota_peak_paged_pool_usage: usize,
            quota_paged_pool_usage: usize,
            quota_peak_non_paged_pool_usage: usize,
            quota_non_paged_pool_usage: usize,
            pagefile_usage: usize,
            peak_pagefile_usage: usize,
        }

        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetCurrentProcess() -> *mut c_void;
            fn GetProcessTimes(
                h_process: *mut c_void,
                creation_time: *mut FileTime,
                exit_time: *mut FileTime,
                kernel_time: *mut FileTime,
                user_time: *mut FileTime,
            ) -> i32;
            fn K32GetProcessMemoryInfo(
                h_process: *mut c_void,
                ppsmem_counters: *mut ProcessMemoryCounters,
                cb: u32,
            ) -> i32;
        }

        fn filetime_to_u64(ft: &FileTime) -> u64 {
            (u64::from(ft.high_date_time) << 32) | u64::from(ft.low_date_time)
        }

        // SAFETY: `GetCurrentProcess` returns a pseudo-handle that does not need closing.
        let handle = unsafe { GetCurrentProcess() };
        let mut creation = MaybeUninit::<FileTime>::zeroed();
        let mut exit = MaybeUninit::<FileTime>::zeroed();
        let mut kernel = MaybeUninit::<FileTime>::zeroed();
        let mut user = MaybeUninit::<FileTime>::zeroed();

        // SAFETY: All four `FileTime` pointers refer to valid writable stack memory.
        let times_ok = unsafe {
            GetProcessTimes(
                handle,
                creation.as_mut_ptr(),
                exit.as_mut_ptr(),
                kernel.as_mut_ptr(),
                user.as_mut_ptr(),
            )
        };
        if times_ok == 0 {
            return Err(ProcessMetricsError::ReadFailed {
                detail: "GetProcessTimes failed".into(),
            });
        }
        // SAFETY: `GetProcessTimes` succeeded and initialized `kernel` and `user`.
        let kernel = unsafe { kernel.assume_init() };
        let user = unsafe { user.assume_init() };

        let mut counters = MaybeUninit::<ProcessMemoryCounters>::zeroed();
        let cb = u32::try_from(size_of::<ProcessMemoryCounters>()).unwrap_or(0);
        // SAFETY: `counters` matches `PROCESS_MEMORY_COUNTERS` and `cb` is its exact byte size.
        let mem_ok = unsafe { K32GetProcessMemoryInfo(handle, counters.as_mut_ptr(), cb) };
        if mem_ok == 0 {
            return Err(ProcessMetricsError::ReadFailed {
                detail: "K32GetProcessMemoryInfo failed".into(),
            });
        }
        // SAFETY: `K32GetProcessMemoryInfo` succeeded and initialized `counters`.
        let counters = unsafe { counters.assume_init() };

        let total_100ns = filetime_to_u64(&kernel).saturating_add(filetime_to_u64(&user));
        let cpu_time = Duration::from_nanos(total_100ns.saturating_mul(100));
        let rss_bytes = u64::try_from(counters.working_set_size).unwrap_or(u64::MAX);

        Ok(ProcessMetricsSnapshot {
            rss_bytes,
            cpu_time,
        })
    }

    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    pub(super) fn read_current_process_metrics()
    -> Result<ProcessMetricsSnapshot, ProcessMetricsError> {
        Err(ProcessMetricsError::Unsupported)
    }
}
