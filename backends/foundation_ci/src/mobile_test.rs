//! Plan and run serialized mobile acceptance and visual tests per device.

pub use crate::mobile_report::{
    compute_step_latency, evaluate_speedgate, render_html_report, render_junit_xml,
    summarize_report_latencies, write_failure_bundle, write_html_report, write_junit_report,
    FailureArtifacts, FailureBundle, SpeedgateConfig, SpeedgateRegression, StepLatency,
};
use crate::CiEnvironment;
use clap::Args;
use foundation_tasks::{
    Cancellation, OutputStream, ProcessCommand, TaskContext, TaskEnv, TaskError, TaskOutput,
    TaskResult, TaskSet,
};
use futures_util::{future::BoxFuture, FutureExt};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    ffi::{OsStr, OsString},
    fs::{self, File, OpenOptions, TryLockError},
    io::{self, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    time::Duration,
};

/// Default path to the mobile test configuration file relative to workspace root.
pub const DEFAULT_CONFIG_PATH: &str = "ci/mobile-tests.yaml";
/// Default wait interval between lock attempts in milliseconds.
pub const DEFAULT_LOCK_POLL_MILLIS: u64 = 25;
/// Default maximum time to wait for a device lock in seconds.
pub const DEFAULT_LOCK_TIMEOUT_SECONDS: u64 = 1800;
/// Default maximum time to wait for one test step in seconds.
/// Matches standard continuous integration (CI) mobile suite step budgets.
pub const DEFAULT_STEP_TIMEOUT_SECONDS: u64 = 300;
/// Default retry count after a failed test step.
pub const DEFAULT_STEP_RETRIES: u32 = 0;
/// Default wait interval before retrying a failed test step in milliseconds.
pub const DEFAULT_RETRY_DELAY_MILLIS: u64 = 1_000;
/// Default maximum time to wait for a device health preflight check in seconds.
pub const DEFAULT_PREFLIGHT_TIMEOUT_SECONDS: u64 = 15;
/// Default maximum number of diagnostic lines kept per failed test step.
pub const DEFAULT_DIAGNOSTIC_TAIL_LINES: usize = 40;
/// Default maximum byte length kept for each diagnostic line.
pub const DEFAULT_DIAGNOSTIC_LINE_BYTES: usize = 512;
/// Default maximum byte count captured from a preflight command stdout stream.
pub const DEFAULT_PREFLIGHT_CAPTURE_BYTES: usize = 2 * 1024 * 1024;
/// Default maximum byte length buffered for one Cargo prebuild JSON line.
pub const DEFAULT_PREBUILD_LINE_BYTES: usize = 1024 * 1024;
/// Default maximum parallel Android devices claimed by the mobile runner.
/// Conservative default (1) protects host memory and processor capacity.
pub const DEFAULT_MAX_PARALLEL_ANDROID: usize = 1;
/// Default maximum parallel iOS simulators claimed by the mobile runner.
/// Conservative default (1) protects host memory and processor capacity.
pub const DEFAULT_MAX_PARALLEL_IOS: usize = 1;
/// Default maximum byte size read from a `--timing-history` JSON report file (4 MiB).
pub const DEFAULT_TIMING_HISTORY_MAX_BYTES: usize = 4 * 1024 * 1024;

const LOCK_DIR_ENV: &str = "EWE_MOBILE_TEST_LOCK_DIR";
const CARGO_BIN_ENV: &str = "EWE_MOBILE_TEST_CARGO_BIN";
const ADB_BIN_ENV: &str = "EWE_MOBILE_TEST_ADB_BIN";
const XCRUN_BIN_ENV: &str = "EWE_MOBILE_TEST_XCRUN_BIN";
const SKIP_PREFLIGHT_ENV: &str = "EWE_MOBILE_TEST_SKIP_PREFLIGHT";
const APP_ID_ENV: &str = "EWE_MOBILE_TEST_APP_ID";

/// Alias for [`RunnerConfig`] for callers that use the mobile test config name.
pub type MobileTestConfig = RunnerConfig;

/// Target mobile platform for test execution.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MobilePlatform {
    Android,
    Ios,
}

impl MobilePlatform {
    /// Parse a platform name from command-line arguments or configuration.
    ///
    /// # Errors
    /// Returns an error when the platform name is not `android` or `ios`.
    pub fn parse(raw: &str) -> Result<Self, TaskError> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "android" => Ok(Self::Android),
            "ios" => Ok(Self::Ios),
            other => Err(TaskError::operation(format!(
                "Unknown mobile platform {other:?}. Expected android or ios."
            ))),
        }
    }

    /// Return the canonical lowercase platform name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Android => "android",
            Self::Ios => "ios",
        }
    }

    /// Return the default environment variable that selects the device.
    #[must_use]
    pub const fn default_device_env(self) -> &'static str {
        match self {
            Self::Android => "EWE_ANDROID_SERIAL",
            Self::Ios => "EWE_IOS_UDID",
        }
    }
}

/// Mobile test suite category under `component_explorer`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MobileSuite {
    Acceptance,
    Visuals,
}

impl MobileSuite {
    /// Return the canonical lowercase suite name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Acceptance => "acceptance",
            Self::Visuals => "visuals",
        }
    }
}

/// Suite selection requested on the command line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SuiteSelection {
    Acceptance,
    Visuals,
    All,
}

impl SuiteSelection {
    /// Parse a suite selection value.
    ///
    /// # Errors
    /// Returns an error when the value is not `acceptance`, `visuals`, or `all`.
    pub fn parse(raw: &str) -> Result<Self, TaskError> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "acceptance" => Ok(Self::Acceptance),
            "visuals" => Ok(Self::Visuals),
            "all" => Ok(Self::All),
            other => Err(TaskError::operation(format!(
                "Invalid mobile suite {other:?}. Expected acceptance, visuals, or all."
            ))),
        }
    }

    /// Return the ordered list of suites to execute.
    #[must_use]
    pub const fn suites(self) -> &'static [MobileSuite] {
        match self {
            Self::Acceptance => &[MobileSuite::Acceptance],
            Self::Visuals => &[MobileSuite::Visuals],
            Self::All => &[MobileSuite::Acceptance, MobileSuite::Visuals],
        }
    }
}

/// Runner timing, lockfile, prebuild, preflight, and retry limits.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct RunnerConfig {
    /// Interval between exclusive lock retries in milliseconds.
    pub lock_poll_millis: u64,
    /// Maximum wait duration for a device lock in seconds.
    pub lock_timeout_seconds: u64,
    /// Optional directory that stores per-device lock files.
    pub lock_dir: Option<PathBuf>,
    /// Maximum duration for one test step in seconds.
    pub step_timeout_seconds: u64,
    /// Number of retry attempts after a failed test step.
    pub step_retries: u32,
    /// Wait duration between retry attempts in milliseconds.
    pub retry_delay_millis: u64,
    /// Compile unique test targets once with `--no-run` before running steps.
    pub prebuild: bool,
    /// Check device health before building or acquiring a device lock.
    pub preflight: bool,
    /// Maximum duration for a device health preflight command in seconds.
    pub preflight_timeout_seconds: u64,
    /// Maximum number of diagnostic output lines retained per failed step.
    pub diagnostic_tail_lines: usize,
    /// Maximum byte length retained for each diagnostic line.
    pub diagnostic_line_bytes: usize,
    /// Maximum byte count captured from a preflight command stdout stream.
    pub preflight_capture_bytes: usize,
    /// Maximum byte length buffered for one Cargo prebuild JSON line.
    pub prebuild_line_bytes: usize,
    /// Maximum parallel Android emulators or devices used simultaneously (default: 1).
    pub max_parallel_android: usize,
    /// Maximum parallel iOS simulators used simultaneously (default: 1).
    pub max_parallel_ios: usize,
    /// Clean the target application data container between suites when enabled (default: false).
    pub clean_app_container: bool,
    /// Maximum byte size read from a `--timing-history` report file (default: 4 MiB).
    pub timing_history_max_bytes: usize,
}

impl Default for RunnerConfig {
    fn default() -> Self {
        Self {
            lock_poll_millis: DEFAULT_LOCK_POLL_MILLIS,
            lock_timeout_seconds: DEFAULT_LOCK_TIMEOUT_SECONDS,
            lock_dir: None,
            step_timeout_seconds: DEFAULT_STEP_TIMEOUT_SECONDS,
            step_retries: DEFAULT_STEP_RETRIES,
            retry_delay_millis: DEFAULT_RETRY_DELAY_MILLIS,
            prebuild: true,
            preflight: true,
            preflight_timeout_seconds: DEFAULT_PREFLIGHT_TIMEOUT_SECONDS,
            diagnostic_tail_lines: DEFAULT_DIAGNOSTIC_TAIL_LINES,
            diagnostic_line_bytes: DEFAULT_DIAGNOSTIC_LINE_BYTES,
            preflight_capture_bytes: DEFAULT_PREFLIGHT_CAPTURE_BYTES,
            prebuild_line_bytes: DEFAULT_PREBUILD_LINE_BYTES,
            max_parallel_android: DEFAULT_MAX_PARALLEL_ANDROID,
            max_parallel_ios: DEFAULT_MAX_PARALLEL_IOS,
            clean_app_container: false,
            timing_history_max_bytes: DEFAULT_TIMING_HISTORY_MAX_BYTES,
        }
    }
}

impl RunnerConfig {
    /// Override the lock poll interval in milliseconds.
    #[must_use]
    pub const fn with_lock_poll_millis(mut self, millis: u64) -> Self {
        self.lock_poll_millis = millis;
        self
    }

    /// Override the maximum lock wait duration in seconds.
    #[must_use]
    pub const fn with_lock_timeout_seconds(mut self, seconds: u64) -> Self {
        self.lock_timeout_seconds = seconds;
        self
    }

    /// Override the directory used to store per-device lock files.
    #[must_use]
    pub fn with_lock_dir(mut self, dir: impl Into<PathBuf>) -> Self {
        self.lock_dir = Some(dir.into());
        self
    }

    /// Override the maximum duration for one test step in seconds.
    #[must_use]
    pub const fn with_step_timeout_seconds(mut self, seconds: u64) -> Self {
        self.step_timeout_seconds = seconds;
        self
    }

    /// Override the retry count after a failed test step.
    #[must_use]
    pub const fn with_step_retries(mut self, retries: u32) -> Self {
        self.step_retries = retries;
        self
    }

    /// Override the wait interval between retry attempts in milliseconds.
    #[must_use]
    pub const fn with_retry_delay_millis(mut self, millis: u64) -> Self {
        self.retry_delay_millis = millis;
        self
    }

    /// Enable or disable the `--no-run` target prebuild phase.
    #[must_use]
    pub const fn with_prebuild(mut self, enabled: bool) -> Self {
        self.prebuild = enabled;
        self
    }

    /// Enable or disable the device health preflight check.
    #[must_use]
    pub const fn with_preflight(mut self, enabled: bool) -> Self {
        self.preflight = enabled;
        self
    }

    /// Override the maximum duration for a device health preflight check.
    #[must_use]
    pub const fn with_preflight_timeout_seconds(mut self, seconds: u64) -> Self {
        self.preflight_timeout_seconds = seconds;
        self
    }

    /// Override the maximum number of diagnostic lines kept per failed step.
    #[must_use]
    pub const fn with_diagnostic_tail_lines(mut self, lines: usize) -> Self {
        self.diagnostic_tail_lines = lines;
        self
    }

    /// Override the maximum byte length kept for each diagnostic line.
    #[must_use]
    pub const fn with_diagnostic_line_bytes(mut self, bytes: usize) -> Self {
        self.diagnostic_line_bytes = bytes;
        self
    }

    /// Override the maximum byte count captured from a preflight command.
    #[must_use]
    pub const fn with_preflight_capture_bytes(mut self, bytes: usize) -> Self {
        self.preflight_capture_bytes = bytes;
        self
    }

    /// Override the maximum byte length buffered for one Cargo prebuild JSON line.
    #[must_use]
    pub const fn with_prebuild_line_bytes(mut self, bytes: usize) -> Self {
        self.prebuild_line_bytes = bytes;
        self
    }

    /// Override the maximum parallel Android devices claimed by the runner.
    #[must_use]
    pub const fn with_max_parallel_android(mut self, count: usize) -> Self {
        self.max_parallel_android = count;
        self
    }

    /// Override the maximum parallel iOS simulators claimed by the runner.
    #[must_use]
    pub const fn with_max_parallel_ios(mut self, count: usize) -> Self {
        self.max_parallel_ios = count;
        self
    }

    /// Enable or disable application data container cleanup between suites.
    #[must_use]
    pub const fn with_clean_app_container(mut self, enabled: bool) -> Self {
        self.clean_app_container = enabled;
        self
    }

    /// Override the maximum byte size read from a `--timing-history` report file.
    #[must_use]
    pub const fn with_timing_history_max_bytes(mut self, bytes: usize) -> Self {
        self.timing_history_max_bytes = bytes;
        self
    }

    /// Return the configured parallel device cap for `platform`.
    #[must_use]
    pub const fn max_parallel_for(&self, platform: MobilePlatform) -> usize {
        match platform {
            MobilePlatform::Android => self.max_parallel_android,
            MobilePlatform::Ios => self.max_parallel_ios,
        }
    }
}

/// Default device and Cargo profile settings for one platform.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct PlatformDefaults {
    /// Default emulator serial or simulator identifier.
    pub device: String,
    /// Optional environment variable name that receives the device identifier.
    #[serde(default)]
    pub device_env: Option<String>,
    /// Default Cargo profile for test execution.
    pub profile: String,
}

/// Suite command configuration for one platform and suite pair.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct SuiteConfig {
    /// Cargo package name to test.
    pub package: String,
    /// Cargo integration test target name.
    pub test: String,
    /// Comma-separated Cargo feature list.
    pub features: String,
    /// Extra arguments appended after the test filter.
    #[serde(default)]
    pub extra_args: Vec<String>,
    /// Filter template with `{component}` placeholder.
    pub filter_template: String,
    /// Explicit filter overrides keyed by component name.
    #[serde(default)]
    pub component_filters: BTreeMap<String, String>,
    /// Test name substrings passed as `--skip <pattern>` keyed by component name.
    #[serde(default)]
    pub component_skips: BTreeMap<String, Vec<String>>,
}

impl SuiteConfig {
    /// Resolve the Cargo test filter string for one component.
    #[must_use]
    pub fn resolve_filter(&self, component: &str, override_filter: Option<&str>) -> String {
        if let Some(explicit) = override_filter {
            return explicit.to_owned();
        }
        if let Some(custom) = self.component_filters.get(component) {
            return custom.clone();
        }
        self.filter_template.replace("{component}", component)
    }

    /// Resolve extra arguments for one component, appending `--skip` exclusions when no
    /// explicit CLI filter override is active.
    #[must_use]
    pub fn resolve_extra_args(
        &self,
        component: &str,
        override_filter: Option<&str>,
    ) -> Vec<String> {
        let mut args = self.extra_args.clone();
        if override_filter.is_none() {
            if let Some(skips) = self.component_skips.get(component) {
                for skip in skips {
                    args.push("--skip".to_owned());
                    args.push(skip.clone());
                }
            }
        }
        args
    }
}

/// Parsed and validated mobile test configuration from `ci/mobile-tests.yaml`.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct MobileTestsConfig {
    /// Runner lock, timeout, retry, prebuild, and preflight settings.
    #[serde(default)]
    pub runner: RunnerConfig,
    /// Platform default device and profile settings.
    pub defaults: BTreeMap<String, PlatformDefaults>,
    /// Suite recipes keyed by platform then suite name.
    pub suites: BTreeMap<String, BTreeMap<String, SuiteConfig>>,
    /// Named component groups such as `tier1`, `tier2`, and `all`.
    pub groups: BTreeMap<String, Vec<String>>,
}

impl MobileTestsConfig {
    /// Parse and validate mobile test configuration from a YAML string.
    ///
    /// # Errors
    /// Returns an error when YAML parsing or configuration validation fails.
    pub fn from_yaml_str(raw: &str) -> Result<Self, TaskError> {
        let config: Self = serde_yaml_ng::from_str(raw)
            .map_err(|error| TaskError::operation(format!("Invalid mobile test YAML: {error}")))?;
        config.validate()?;
        Ok(config)
    }

    /// Load, parse, and validate mobile test configuration from disk.
    ///
    /// # Errors
    /// Returns an error when the file cannot be read or validation fails.
    pub fn from_path(path: &Path) -> Result<Self, TaskError> {
        let raw = fs::read_to_string(path).map_err(|error| {
            TaskError::operation(format!(
                "Cannot read mobile test config {}: {error}",
                path.display()
            ))
        })?;
        Self::from_yaml_str(&raw)
    }

    /// Validate runner limits, platform defaults, suites, and groups.
    ///
    /// # Errors
    /// Returns an error when required fields or references are invalid.
    pub fn validate(&self) -> Result<(), TaskError> {
        validate_runner_config(&self.runner)?;
        for platform in [MobilePlatform::Android, MobilePlatform::Ios] {
            let key = platform.as_str();
            let defaults = self.defaults.get(key).ok_or_else(|| {
                TaskError::operation(format!("Missing defaults section for platform {key}"))
            })?;
            if defaults.device.trim().is_empty() || defaults.profile.trim().is_empty() {
                return Err(TaskError::operation(format!(
                    "Platform {key} defaults require non-empty device and profile"
                )));
            }
            let platform_suites = self.suites.get(key).ok_or_else(|| {
                TaskError::operation(format!("Missing suites section for platform {key}"))
            })?;
            for suite in [MobileSuite::Acceptance, MobileSuite::Visuals] {
                let suite_key = suite.as_str();
                let cfg = platform_suites.get(suite_key).ok_or_else(|| {
                    TaskError::operation(format!("Missing suite {key}.{suite_key}"))
                })?;
                validate_suite(key, suite_key, cfg)?;
            }
        }
        for (group, items) in &self.groups {
            for item in items {
                if item.trim().is_empty() {
                    return Err(TaskError::operation(format!(
                        "Group {group} contains an empty component name"
                    )));
                }
            }
        }
        Ok(())
    }

    /// Return the set of all known component names across groups and filters.
    #[must_use]
    pub fn known_components(&self) -> BTreeSet<String> {
        let mut names = BTreeSet::new();
        for items in self.groups.values() {
            for item in items {
                names.insert(item.clone());
            }
        }
        for platform_suites in self.suites.values() {
            for suite in platform_suites.values() {
                for key in suite.component_filters.keys() {
                    names.insert(key.clone());
                }
            }
        }
        names
    }

    /// Resolve an ordered, deduplicated component list from group and CSV inputs.
    ///
    /// # Errors
    /// Returns an error when a requested group or component is unknown.
    pub fn resolve_components(
        &self,
        group: Option<&str>,
        components: &[String],
    ) -> Result<Vec<String>, TaskError> {
        let known = self.known_components();
        let mut selected = Vec::new();
        let mut seen = BTreeSet::new();

        let effective_group = if group.is_none() && components.is_empty() {
            Some("all")
        } else {
            group
        };

        if let Some(group_name) = effective_group {
            let group_items = self.groups.get(group_name).ok_or_else(|| {
                TaskError::operation(format!("Unknown mobile test group: {group_name}"))
            })?;
            for item in group_items {
                if seen.insert(item.clone()) {
                    selected.push(item.clone());
                }
            }
        }

        for raw in components {
            let name = raw.trim();
            if name.is_empty() {
                return Err(TaskError::operation(
                    "Empty component name in --components list",
                ));
            }
            if !known.contains(name) {
                return Err(TaskError::operation(format!(
                    "Unknown mobile test component: {name}"
                )));
            }
            if seen.insert(name.to_owned()) {
                selected.push(name.to_owned());
            }
        }

        Ok(selected)
    }

    /// Build the ordered per-platform execution plan for the given request.
    ///
    /// # Errors
    /// Returns an error when platforms, groups, or components are invalid.
    pub fn build_plan(&self, request: &PlanRequest) -> Result<Vec<PlatformPlan>, TaskError> {
        if request.platforms.is_empty() {
            return Err(TaskError::operation(
                "At least one target platform is required",
            ));
        }
        if let Some(device) = request.device.as_deref() {
            if device.trim().is_empty() {
                return Err(TaskError::operation("Device override cannot be empty"));
            }
        }
        if let Some(profile) = request.profile.as_deref() {
            if profile.trim().is_empty() {
                return Err(TaskError::operation("Profile override cannot be empty"));
            }
        }

        let components = self.resolve_components(request.group.as_deref(), &request.components)?;
        let mut plans = Vec::with_capacity(request.platforms.len());

        for &platform in &request.platforms {
            let key = platform.as_str();
            let defaults = self.defaults.get(key).ok_or_else(|| {
                TaskError::operation(format!("Missing defaults for platform {key}"))
            })?;
            let platform_suites = self.suites.get(key).ok_or_else(|| {
                TaskError::operation(format!("Missing suites for platform {key}"))
            })?;
            let device = request
                .device
                .as_deref()
                .unwrap_or(&defaults.device)
                .trim()
                .to_owned();
            let profile = request
                .profile
                .as_deref()
                .unwrap_or(&defaults.profile)
                .trim()
                .to_owned();
            let device_env = defaults
                .device_env
                .clone()
                .unwrap_or_else(|| platform.default_device_env().to_owned());
            let lock_path = device_lock_path(&request.lock_dir, platform, &device);

            let mut steps = Vec::new();
            for &suite in request.suite.suites() {
                let suite_cfg = platform_suites.get(suite.as_str()).ok_or_else(|| {
                    TaskError::operation(format!("Missing suite {key}.{}", suite.as_str()))
                })?;
                for component in &components {
                    let filter = suite_cfg.resolve_filter(component, request.filter.as_deref());
                    let extra_args =
                        suite_cfg.resolve_extra_args(component, request.filter.as_deref());
                    steps.push(PlannedStep {
                        component: component.clone(),
                        suite,
                        package: suite_cfg.package.clone(),
                        test_target: suite_cfg.test.clone(),
                        features: suite_cfg.features.clone(),
                        filter,
                        extra_args,
                    });
                }
            }

            plans.push(PlatformPlan {
                platform,
                device,
                device_env,
                profile,
                lock_path,
                steps,
            });
        }

        Ok(plans)
    }
}

fn validate_runner_config(runner: &RunnerConfig) -> Result<(), TaskError> {
    if runner.lock_poll_millis == 0 {
        return Err(TaskError::operation(
            "runner.lock_poll_millis must be greater than zero",
        ));
    }
    if runner.lock_timeout_seconds == 0 {
        return Err(TaskError::operation(
            "runner.lock_timeout_seconds must be greater than zero",
        ));
    }
    if runner.step_timeout_seconds == 0 {
        return Err(TaskError::operation(
            "runner.step_timeout_seconds must be greater than zero",
        ));
    }
    if runner.preflight_timeout_seconds == 0 {
        return Err(TaskError::operation(
            "runner.preflight_timeout_seconds must be greater than zero",
        ));
    }
    if runner.diagnostic_line_bytes == 0 {
        return Err(TaskError::operation(
            "runner.diagnostic_line_bytes must be greater than zero",
        ));
    }
    if runner.preflight_capture_bytes == 0 {
        return Err(TaskError::operation(
            "runner.preflight_capture_bytes must be greater than zero",
        ));
    }
    if runner.prebuild_line_bytes == 0 {
        return Err(TaskError::operation(
            "runner.prebuild_line_bytes must be greater than zero",
        ));
    }
    if runner.max_parallel_android == 0 {
        return Err(TaskError::operation(
            "runner.max_parallel_android must be greater than zero",
        ));
    }
    if runner.max_parallel_ios == 0 {
        return Err(TaskError::operation(
            "runner.max_parallel_ios must be greater than zero",
        ));
    }
    if runner.timing_history_max_bytes == 0 {
        return Err(TaskError::operation(
            "runner.timing_history_max_bytes must be greater than zero",
        ));
    }
    Ok(())
}

fn validate_suite(platform: &str, suite: &str, cfg: &SuiteConfig) -> Result<(), TaskError> {
    if cfg.package.trim().is_empty()
        || cfg.test.trim().is_empty()
        || cfg.features.trim().is_empty()
        || cfg.filter_template.trim().is_empty()
    {
        return Err(TaskError::operation(format!(
            "Suite {platform}.{suite} requires non-empty package, test, features, and filter_template"
        )));
    }
    Ok(())
}

/// Parameters for building a serialized mobile test execution plan.
#[derive(Debug, Clone)]
pub struct PlanRequest {
    /// Ordered, deduplicated platforms to test.
    pub platforms: Vec<MobilePlatform>,
    /// Optional named component group.
    pub group: Option<String>,
    /// Optional comma-separated component list.
    pub components: Vec<String>,
    /// Suite selection (`acceptance`, `visuals`, or `all`).
    pub suite: SuiteSelection,
    /// Optional device identifier override.
    pub device: Option<String>,
    /// Optional Cargo profile override.
    pub profile: Option<String>,
    /// Optional explicit Cargo test filter override.
    pub filter: Option<String>,
    /// Directory where per-device lock files are created.
    pub lock_dir: PathBuf,
}

/// Unique Cargo integration test build target inside a platform plan.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BuildTarget {
    /// Cargo package name.
    pub package: String,
    /// Cargo integration test target name.
    pub test_target: String,
    /// Cargo feature list passed to `--features`.
    pub features: String,
}

impl BuildTarget {
    /// Return Cargo arguments that compile this test target once with `--no-run`.
    #[must_use]
    pub fn cargo_prebuild_args(&self, profile: &str) -> Vec<String> {
        vec![
            "test".to_owned(),
            "--offline".to_owned(),
            "--locked".to_owned(),
            "--profile".to_owned(),
            profile.to_owned(),
            "-p".to_owned(),
            self.package.clone(),
            "--features".to_owned(),
            self.features.clone(),
            "--test".to_owned(),
            self.test_target.clone(),
            "--no-run".to_owned(),
            "--message-format=json-render-diagnostics".to_owned(),
        ]
    }

    /// Format the shell-safe prebuild command for logs and `--dry-run`.
    ///
    /// # Errors
    /// Returns an error when shell quoting fails.
    pub fn format_command(&self, cargo_bin: &OsStr, profile: &str) -> Result<String, TaskError> {
        let args = self.cargo_prebuild_args(profile);
        shlex::try_join(
            std::iter::once(cargo_bin.to_string_lossy().into_owned())
                .chain(args)
                .collect::<Vec<_>>()
                .iter()
                .map(String::as_str),
        )
        .map_err(TaskError::operation)
    }
}

/// Serialized execution plan for one platform and device lock domain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlatformPlan {
    /// Target mobile platform.
    pub platform: MobilePlatform,
    /// Target device serial or simulator identifier.
    pub device: String,
    /// Environment variable name that receives `device`.
    pub device_env: String,
    /// Cargo build profile.
    pub profile: String,
    /// Exclusive lock file path for this platform and device.
    pub lock_path: PathBuf,
    /// Ordered test steps to run while holding `lock_path`.
    pub steps: Vec<PlannedStep>,
}

impl PlatformPlan {
    /// Return the ordered, deduplicated Cargo build targets in this plan.
    #[must_use]
    pub fn unique_build_targets(&self) -> Vec<BuildTarget> {
        let mut seen = BTreeSet::new();
        let mut targets = Vec::new();
        for step in &self.steps {
            let target = step.build_target();
            if seen.insert(target.clone()) {
                targets.push(target);
            }
        }
        targets
    }
}

/// Single test step in a serialized mobile test plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedStep {
    /// Component name from the configuration group or CLI selection.
    pub component: String,
    /// Suite category (`acceptance` or `visuals`).
    pub suite: MobileSuite,
    /// Cargo package name.
    pub package: String,
    /// Cargo integration test target name.
    pub test_target: String,
    /// Cargo feature list passed to `--features`.
    pub features: String,
    /// Cargo test filter passed after `--`.
    pub filter: String,
    /// Extra test binary arguments appended after `filter`.
    pub extra_args: Vec<String>,
}

impl PlannedStep {
    /// Return the Cargo build target that produces the binary for this step.
    #[must_use]
    pub fn build_target(&self) -> BuildTarget {
        BuildTarget {
            package: self.package.clone(),
            test_target: self.test_target.clone(),
            features: self.features.clone(),
        }
    }

    /// Return arguments passed directly to a prebuilt test binary.
    #[must_use]
    pub fn direct_binary_args(&self) -> Vec<String> {
        let mut args = vec![self.filter.clone()];
        args.extend(self.extra_args.iter().cloned());
        args
    }

    /// Return the exact Cargo argument vector for this step.
    #[must_use]
    pub fn cargo_args(&self, profile: &str) -> Vec<String> {
        let mut args = vec![
            "test".to_owned(),
            "--offline".to_owned(),
            "--locked".to_owned(),
            "--profile".to_owned(),
            profile.to_owned(),
            "-p".to_owned(),
            self.package.clone(),
            "--features".to_owned(),
            self.features.clone(),
            "--test".to_owned(),
            self.test_target.clone(),
            "--".to_owned(),
            self.filter.clone(),
        ];
        args.extend(self.extra_args.iter().cloned());
        args
    }

    /// Format the shell-safe Cargo command line for logs and `--dry-run`.
    ///
    /// # Errors
    /// Returns an error when shell quoting fails.
    pub fn format_command(
        &self,
        cargo_bin: &OsStr,
        device_env: &str,
        device: &str,
        profile: &str,
    ) -> Result<String, TaskError> {
        let args = self.cargo_args(profile);
        let joined = shlex::try_join(
            std::iter::once(cargo_bin.to_string_lossy().into_owned())
                .chain(args)
                .collect::<Vec<_>>()
                .iter()
                .map(String::as_str),
        )
        .map_err(TaskError::operation)?;
        let env_value = shlex::try_quote(device).map_err(TaskError::operation)?;
        Ok(format!("{device_env}={env_value} {joined}"))
    }

    /// Format the shell-safe direct test binary command line for logs.
    ///
    /// # Errors
    /// Returns an error when shell quoting fails.
    pub fn format_direct_command(
        &self,
        executable: &Path,
        device_env: &str,
        device: &str,
    ) -> Result<String, TaskError> {
        let args = self.direct_binary_args();
        let joined = shlex::try_join(
            std::iter::once(executable.to_string_lossy().into_owned())
                .chain(args)
                .collect::<Vec<_>>()
                .iter()
                .map(String::as_str),
        )
        .map_err(TaskError::operation)?;
        let env_value = shlex::try_quote(device).map_err(TaskError::operation)?;
        Ok(format!("{device_env}={env_value} {joined}"))
    }
}

/// Process identity stored inside a per-device lock file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceLockRecord {
    /// Operating system process identifier (PID).
    pub pid: u32,
    /// Coordinated Universal Time (UTC) process start timestamp from `ps -o lstart=`.
    pub lstart: Option<String>,
}

impl DeviceLockRecord {
    /// Capture the process identifier and start timestamp for the current process.
    #[must_use]
    pub fn current_process() -> Self {
        let pid = std::process::id();
        Self {
            pid,
            lstart: query_process_lstart(pid),
        }
    }

    /// Parse a lock file record from `key=value` lines.
    #[must_use]
    pub fn parse(raw: &str) -> Option<Self> {
        let mut pid = None;
        let mut lstart = None;
        for line in raw.lines() {
            let trimmed = line.trim();
            if let Some(value) = trimmed.strip_prefix("pid=") {
                pid = value.trim().parse::<u32>().ok();
            } else if let Some(value) = trimmed.strip_prefix("lstart=") {
                let text = value.trim();
                if !text.is_empty() {
                    lstart = Some(text.to_owned());
                }
            }
        }
        pid.map(|pid| Self { pid, lstart })
    }

    /// Serialize the lock record into `key=value` lines.
    #[must_use]
    pub fn format(&self) -> String {
        match &self.lstart {
            Some(lstart) if !lstart.trim().is_empty() => {
                format!("pid={}\nlstart={}\n", self.pid, lstart.trim())
            }
            _ => format!("pid={}\n", self.pid),
        }
    }
}

/// Result of checking whether a lock file owner is still alive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LockLiveness {
    /// Process identifier is alive and matches the recorded start timestamp.
    Alive,
    /// Process identifier is alive, but the lock file has no start timestamp.
    AliveWithoutStartTime,
    /// Process identifier does not exist.
    Dead,
    /// Process identifier exists, but belongs to a newer process.
    RecycledPid {
        /// Start timestamp stored inside the lock file.
        recorded_lstart: String,
        /// Start timestamp reported for the current process with that identifier.
        current_lstart: String,
    },
    /// Liveness could not be checked on this platform or environment.
    Unknown,
}

impl LockLiveness {
    /// Return `true` when the recorded lock owner is definitely no longer running.
    #[must_use]
    pub const fn is_stale(&self) -> bool {
        matches!(self, Self::Dead | Self::RecycledPid { .. })
    }
}

/// Query the UTC process start timestamp (`ps -o lstart= -p <pid>`) on Unix hosts.
#[must_use]
pub fn query_process_lstart(pid: u32) -> Option<String> {
    #[cfg(unix)]
    {
        let output = std::process::Command::new("ps")
            .env("TZ", "UTC")
            .env("LC_ALL", "C")
            .args(["-o", "lstart=", "-p", &pid.to_string()])
            .output()
            .ok()?;
        if !output.status.success() {
            return None;
        }
        let text = String::from_utf8_lossy(&output.stdout).trim().to_owned();
        if text.is_empty() {
            None
        } else {
            Some(text)
        }
    }
    #[cfg(not(unix))]
    {
        let _ = pid;
        None
    }
}

/// Validate both process identifier liveness and start-timestamp match for a lock record.
#[must_use]
pub fn check_lock_owner_liveness(record: &DeviceLockRecord) -> LockLiveness {
    #[cfg(unix)]
    {
        let Ok(output) = std::process::Command::new("ps")
            .env("TZ", "UTC")
            .env("LC_ALL", "C")
            .args(["-o", "lstart=", "-p", &record.pid.to_string()])
            .output()
        else {
            return LockLiveness::Unknown;
        };
        if !output.status.success() {
            return LockLiveness::Dead;
        }
        let current_lstart = String::from_utf8_lossy(&output.stdout).trim().to_owned();
        if current_lstart.is_empty() {
            return LockLiveness::Dead;
        }
        match &record.lstart {
            Some(recorded) if recorded.trim() == current_lstart => LockLiveness::Alive,
            Some(recorded) => LockLiveness::RecycledPid {
                recorded_lstart: recorded.trim().to_owned(),
                current_lstart,
            },
            None => LockLiveness::AliveWithoutStartTime,
        }
    }
    #[cfg(not(unix))]
    {
        let _ = record;
        LockLiveness::Unknown
    }
}

/// Read and parse the owner record from a device lock file.
///
/// # Errors
/// Returns an error when the file cannot be read for a reason other than missing file.
pub fn inspect_lock_file(path: &Path) -> Result<Option<DeviceLockRecord>, TaskError> {
    match fs::read_to_string(path) {
        Ok(raw) => Ok(DeviceLockRecord::parse(&raw)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(TaskError::operation(format!(
            "Cannot read device lock file {}: {error}",
            path.display()
        ))),
    }
}

/// Extract the compiled test binary path from Cargo JSON lines.
#[must_use]
pub fn parse_test_executable_from_cargo_json(stdout: &str, test_target: &str) -> Option<PathBuf> {
    let mut executable = None;
    for line in stdout.lines() {
        if let Some(found) = parse_cargo_artifact_line(line, test_target) {
            executable = Some(found);
        }
    }
    executable
}

fn parse_cargo_artifact_line(line: &str, test_target: &str) -> Option<PathBuf> {
    let value: serde_json::Value = serde_json::from_str(line.trim()).ok()?;
    if value.get("reason")?.as_str()? != "compiler-artifact" {
        return None;
    }
    let target = value.get("target")?;
    if target.get("name")?.as_str()? != test_target {
        return None;
    }
    let is_test_profile = value
        .get("profile")
        .and_then(|profile| profile.get("test"))
        .and_then(serde_json::Value::as_bool)
        .unwrap_or(false);
    let is_test_kind = target
        .get("kind")
        .and_then(serde_json::Value::as_array)
        .is_some_and(|kinds| kinds.iter().any(|kind| kind.as_str() == Some("test")));
    if !is_test_profile && !is_test_kind {
        return None;
    }
    let path = value.get("executable")?.as_str()?.trim();
    if path.is_empty() {
        None
    } else {
        Some(PathBuf::from(path))
    }
}

/// Validate stdout from `adb -s <device> get-state`.
///
/// # Errors
/// Returns an actionable error when the reported device state is not `device`.
pub fn validate_adb_state_output(device: &str, stdout: &str) -> Result<(), TaskError> {
    let state = stdout.trim();
    if state == "device" {
        return Ok(());
    }
    let observed = if state.is_empty() { "<empty>" } else { state };
    Err(TaskError::operation(format!(
        "Android device '{device}' failed health preflight (expected adb state 'device', got '{observed}'). Start the emulator or check 'adb devices', or pass --skip-preflight."
    )))
}

#[derive(Deserialize)]
struct SimctlDeviceList {
    devices: BTreeMap<String, Vec<SimctlDevice>>,
}

#[derive(Deserialize)]
struct SimctlDevice {
    udid: String,
    #[serde(default)]
    name: String,
    state: String,
}

/// Validate JSON stdout from `xcrun simctl list devices -j`.
///
/// # Errors
/// Returns an actionable error when the target simulator is missing or not booted.
pub fn validate_simctl_devices_json(device: &str, stdout: &str) -> Result<(), TaskError> {
    let parsed: SimctlDeviceList = serde_json::from_str(stdout).map_err(|error| {
        TaskError::operation(format!(
            "Cannot parse 'xcrun simctl list devices -j' output during preflight: {error}"
        ))
    })?;
    let all_devices: Vec<&SimctlDevice> = parsed.devices.values().flatten().collect();

    if device.eq_ignore_ascii_case("booted") {
        if all_devices.iter().any(|entry| entry.state == "Booted") {
            return Ok(());
        }
        return Err(TaskError::operation(
            "No iOS simulator is in state 'Booted' during health preflight. Boot one with 'xcrun simctl boot <udid>' or pass --skip-preflight.",
        ));
    }

    let found = all_devices
        .iter()
        .find(|entry| entry.udid == device || entry.name == device);
    match found {
        Some(entry) if entry.state == "Booted" => Ok(()),
        Some(entry) => Err(TaskError::operation(format!(
            "iOS simulator '{}' ({}) is in state '{}', not 'Booted', during health preflight. Boot it with 'xcrun simctl boot {}' or pass --skip-preflight.",
            entry.udid, entry.name, entry.state, entry.udid
        ))),
        None => Err(TaskError::operation(format!(
            "iOS simulator '{device}' was not found in 'xcrun simctl list devices -j' during health preflight. Check available simulators or pass --skip-preflight."
        ))),
    }
}

/// Parse ready device serials from `adb devices` output.
///
/// Only entries in state `device` are returned; offline and unauthorized entries are ignored.
#[must_use]
pub fn parse_adb_devices_output(stdout: &str) -> Vec<String> {
    let mut devices = Vec::new();
    let mut seen = BTreeSet::new();
    for line in stdout.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("List of devices") || trimmed.starts_with('*')
        {
            continue;
        }
        let mut parts = trimmed.split_whitespace();
        if let (Some(serial), Some(state)) = (parts.next(), parts.next()) {
            if state == "device" && seen.insert(serial.to_owned()) {
                devices.push(serial.to_owned());
            }
        }
    }
    devices
}

/// Parse booted simulator identifiers from `xcrun simctl list devices booted -j` output.
///
/// # Errors
/// Returns an error when the JSON output cannot be parsed.
pub fn parse_booted_simctl_devices_json(stdout: &str) -> Result<Vec<String>, TaskError> {
    let parsed: SimctlDeviceList = serde_json::from_str(stdout).map_err(|error| {
        TaskError::operation(format!(
            "Cannot parse 'xcrun simctl list devices booted -j' output: {error}"
        ))
    })?;
    let mut devices = Vec::new();
    let mut seen = BTreeSet::new();
    for entry in parsed.devices.values().flatten() {
        if entry.state == "Booted" && seen.insert(entry.udid.clone()) {
            devices.push(entry.udid.clone());
        }
    }
    Ok(devices)
}

/// Load per-step duration history from a prior `--report-json` file within `max_bytes`.
///
/// Keys are `(platform, suite, component)` mapped to `duration_ms`.
///
/// # Errors
/// Returns an error when the file cannot be opened, exceeds `max_bytes`, or cannot be parsed as [`MobileRunReport`].
pub fn load_timing_history(
    path: &Path,
    max_bytes: usize,
) -> Result<BTreeMap<(String, String, String), u64>, TaskError> {
    if max_bytes == 0 {
        return Err(TaskError::operation(
            "timing_history_max_bytes must be greater than zero",
        ));
    }
    let file = File::open(path).map_err(|error| {
        TaskError::operation(format!(
            "Cannot open timing history {}: {error}",
            path.display()
        ))
    })?;
    let limit = u64::try_from(max_bytes)
        .unwrap_or(u64::MAX)
        .saturating_add(1);
    let mut raw = Vec::new();
    file.take(limit).read_to_end(&mut raw).map_err(|error| {
        TaskError::operation(format!(
            "Cannot read timing history {}: {error}",
            path.display()
        ))
    })?;
    if raw.len() > max_bytes {
        return Err(TaskError::operation(format!(
            "Timing history {} exceeds maximum size of {max_bytes} bytes",
            path.display()
        )));
    }
    let report: MobileRunReport = serde_json::from_slice(&raw).map_err(|error| {
        TaskError::operation(format!(
            "Cannot parse timing history {}: {error}",
            path.display()
        ))
    })?;
    let mut map = BTreeMap::new();
    for platform in &report.platforms {
        for step in &platform.steps {
            let key = (
                platform.platform.clone(),
                step.suite.clone(),
                step.component.clone(),
            );
            map.entry(key)
                .and_modify(|existing: &mut u64| *existing = (*existing).max(step.duration_ms))
                .or_insert(step.duration_ms);
        }
    }
    Ok(map)
}

/// Order steps longest-known-first using prior timing history.
///
/// Uses a stable sort so steps without timing history keep their original YAML order.
pub fn order_steps_longest_first(
    steps: &mut [PlannedStep],
    platform: MobilePlatform,
    history: &BTreeMap<(String, String, String), u64>,
) {
    if history.is_empty() {
        return;
    }
    let platform_key = platform.as_str();
    steps.sort_by(|left, right| {
        let left_ms = history
            .get(&(
                platform_key.to_owned(),
                left.suite.as_str().to_owned(),
                left.component.clone(),
            ))
            .copied()
            .unwrap_or(0);
        let right_ms = history
            .get(&(
                platform_key.to_owned(),
                right.suite.as_str().to_owned(),
                right.component.clone(),
            ))
            .copied()
            .unwrap_or(0);
        right_ms.cmp(&left_ms)
    });
}

/// Load non-passed `(platform, suite, component)` step keys from a prior `--report-json` file
/// within `max_bytes` for `--retry-failed`.
///
/// # Errors
/// Returns an error when the file cannot be opened, exceeds `max_bytes`, or cannot be parsed.
pub fn load_failed_steps(
    path: &Path,
    max_bytes: usize,
) -> Result<BTreeSet<(String, String, String)>, TaskError> {
    if max_bytes == 0 {
        return Err(TaskError::operation(
            "timing_history_max_bytes must be greater than zero",
        ));
    }
    let file = File::open(path).map_err(|error| {
        TaskError::operation(format!(
            "Cannot open retry-failed report {}: {error}",
            path.display()
        ))
    })?;
    let limit = u64::try_from(max_bytes)
        .unwrap_or(u64::MAX)
        .saturating_add(1);
    let mut raw = Vec::new();
    file.take(limit).read_to_end(&mut raw).map_err(|error| {
        TaskError::operation(format!(
            "Cannot read retry-failed report {}: {error}",
            path.display()
        ))
    })?;
    if raw.len() > max_bytes {
        return Err(TaskError::operation(format!(
            "Retry-failed report {} exceeds maximum size of {max_bytes} bytes",
            path.display()
        )));
    }
    let report: MobileRunReport = serde_json::from_slice(&raw).map_err(|error| {
        TaskError::operation(format!(
            "Cannot parse retry-failed report {}: {error}",
            path.display()
        ))
    })?;
    let mut failed = BTreeSet::new();
    for platform in &report.platforms {
        for step in &platform.steps {
            if !step.passed {
                failed.insert((
                    platform.platform.clone(),
                    step.suite.clone(),
                    step.component.clone(),
                ));
            }
        }
    }
    Ok(failed)
}

/// Narrow `plan.steps` strictly to steps present in `failed`.
pub fn filter_plan_to_failed_steps(
    plan: &mut PlatformPlan,
    failed: &BTreeSet<(String, String, String)>,
) {
    let platform_key = plan.platform.as_str();
    plan.steps.retain(|step| {
        failed.contains(&(
            platform_key.to_owned(),
            step.suite.as_str().to_owned(),
            step.component.clone(),
        ))
    });
}

/// Structured execution result for one component test step.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct StepReport {
    /// Component name from the configuration group or command line.
    pub component: String,
    /// Suite name (`acceptance` or `visuals`).
    pub suite: String,
    /// Target device serial or simulator identifier that ran this step.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device: Option<String>,
    /// Cargo test filter string.
    pub filter: String,
    /// Whether the step passed within its allowed attempts.
    pub passed: bool,
    /// Total number of execution attempts performed.
    pub attempts: u32,
    /// Exit code of the final attempt when the process exited normally.
    pub exit_code: Option<i32>,
    /// Whether the final attempt exceeded the configured step timeout.
    pub timed_out: bool,
    /// Total elapsed duration across attempts in milliseconds.
    pub duration_ms: u64,
    /// Error summary for the final attempt when the step failed.
    pub error: Option<String>,
    /// Bounded tail of output lines captured from the final failed attempt.
    pub diagnostic_tail: Vec<String>,
}

/// Structured execution report for one mobile platform and device.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PlatformRunReport {
    /// Target mobile platform (`android` or `ios`).
    pub platform: String,
    /// Target device serial or simulator identifier.
    pub device: String,
    /// Cargo profile used for build and test execution.
    pub profile: String,
    /// Elapsed prebuild duration in milliseconds.
    pub prebuild_duration_ms: u64,
    /// Total elapsed execution duration in milliseconds.
    pub total_duration_ms: u64,
    /// Number of steps that passed.
    pub passed: usize,
    /// Number of steps that failed.
    pub failed: usize,
    /// Number of steps that failed initially and passed on retry.
    pub flaky_passed: usize,
    /// Ordered step reports.
    pub steps: Vec<StepReport>,
}

/// Top-level structured report written by `--report-json`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MobileRunReport {
    /// Per-platform execution reports.
    pub platforms: Vec<PlatformRunReport>,
    /// Total passed steps across all platforms.
    pub total_passed: usize,
    /// Total failed steps across all platforms.
    pub total_failed: usize,
    /// Total steps that passed on retry across all platforms.
    pub total_flaky_passed: usize,
}

/// Compute the deterministic per-device lock file path.
#[must_use]
pub fn device_lock_path(lock_dir: &Path, platform: MobilePlatform, device: &str) -> PathBuf {
    let mut hasher = Sha256::new();
    hasher.update(platform.as_str().as_bytes());
    hasher.update(b":");
    hasher.update(device.as_bytes());
    let digest = hex::encode(hasher.finalize());
    let short_hash = &digest[..16];
    lock_dir.join(format!(
        "ewe-mobile-{}-{short_hash}.lock",
        platform.as_str()
    ))
}

#[allow(clippy::struct_excessive_bools)]
#[derive(Args)]
struct MobileTestArgs {
    /// Target platform (`android`, `ios`, or comma-separated `android,ios`).
    #[arg(long, required = true, value_delimiter = ',')]
    platform: Vec<String>,
    /// Named component group from the YAML configuration.
    #[arg(long)]
    group: Option<String>,
    /// Comma-separated component names to run.
    #[arg(long, value_delimiter = ',')]
    components: Vec<String>,
    /// Test suite to execute (`acceptance`, `visuals`, or `all`).
    #[arg(long, default_value = "all")]
    suite: String,
    /// Path to the mobile test YAML configuration file.
    #[arg(long, default_value = DEFAULT_CONFIG_PATH)]
    config: PathBuf,
    /// Override the default target device serial or simulator identifier.
    #[arg(long)]
    device: Option<String>,
    /// Override the default Cargo profile.
    #[arg(long)]
    profile: Option<String>,
    /// Override the resolved test filter for every selected step.
    #[arg(long)]
    filter: Option<String>,
    /// Print the serialized command plan without running tests.
    #[arg(long)]
    dry_run: bool,
    /// Stop on the first failing test step instead of running all steps.
    #[arg(long)]
    fail_fast: bool,
    /// Write the structured JSON run report to this file path.
    #[arg(long)]
    report_json: Option<PathBuf>,
    /// Write a `JUnit` XML run report to this file path.
    #[arg(long)]
    report_junit: Option<PathBuf>,
    /// Write a self-contained HTML run report to this file path.
    #[arg(long)]
    report_html: Option<PathBuf>,
    /// Directory that stores bounded failure bundles for failed steps.
    #[arg(long)]
    artifacts_dir: Option<PathBuf>,
    /// Optional prior `--report-json` file used to schedule steps longest-first.
    #[arg(long)]
    timing_history: Option<PathBuf>,
    /// Optional prior `--report-json` file to rerun strictly failed and timed-out steps.
    #[arg(long)]
    retry_failed: Option<PathBuf>,
    /// Override the maximum number of parallel Android devices claimed by the runner.
    #[arg(long)]
    max_parallel_android: Option<usize>,
    /// Override the maximum number of parallel iOS simulators claimed by the runner.
    #[arg(long)]
    max_parallel_ios: Option<usize>,
    /// Clean the application data container on each claimed device before running suites.
    #[arg(long)]
    clean_app_container: bool,
    /// Override the per-step timeout in seconds.
    #[arg(long)]
    step_timeout_seconds: Option<u64>,
    /// Override the number of retry attempts after a failed step.
    #[arg(long)]
    retries: Option<u32>,
    /// Disable the `--no-run` target prebuild phase.
    #[arg(long)]
    no_prebuild: bool,
    /// Skip the device health preflight check.
    #[arg(long)]
    skip_preflight: bool,
}

/// Register the `ci:mobile-test` task and top-level `mobile-test` subcommand.
///
/// # Errors
/// Returns an error if the task name or path conflicts with another registration.
pub(crate) fn register(set: &mut TaskSet) -> TaskResult {
    set.add(
        "mobile-test",
        "Run serialized mobile acceptance and visual tests per device",
        run_task,
    )?;
    set.expose("mobile-test", &["mobile-test"])
}

#[allow(clippy::too_many_lines)]
async fn run_task(ctx: TaskContext, args: MobileTestArgs) -> TaskResult {
    let host = ctx.require::<CiEnvironment>()?;
    let config_path = resolve_config_path(&host.root, &args.config);
    let mut config = MobileTestsConfig::from_path(&config_path)?;
    apply_cli_runner_overrides(&mut config.runner, &host, &args)?;

    let platforms = parse_platforms(&args.platform)?;
    let suite = SuiteSelection::parse(&args.suite)?;
    let lock_dir = resolve_lock_dir(&config.runner, &host);

    let timing_history = match &args.timing_history {
        Some(path) => {
            let resolved = resolve_config_path(&host.root, path);
            load_timing_history(&resolved, config.runner.timing_history_max_bytes)?
        }
        None => BTreeMap::new(),
    };
    let retry_failed = match &args.retry_failed {
        Some(path) => {
            let resolved = resolve_config_path(&host.root, path);
            Some(load_failed_steps(
                &resolved,
                config.runner.timing_history_max_bytes,
            )?)
        }
        None => None,
    };
    let artifacts_dir = args
        .artifacts_dir
        .as_ref()
        .map(|dir| resolve_config_path(&host.root, dir));

    let request = PlanRequest {
        platforms,
        group: args.group,
        components: args.components,
        suite,
        device: args.device,
        profile: args.profile,
        filter: args.filter,
        lock_dir: lock_dir.clone(),
    };
    let mut plans = config.build_plan(&request)?;
    for plan in &mut plans {
        if let Some(failed) = &retry_failed {
            filter_plan_to_failed_steps(plan, failed);
        }
        order_steps_longest_first(&mut plan.steps, plan.platform, &timing_history);
    }
    let cargo_bin = resolve_cargo_binary(&host);

    if args.dry_run {
        return print_dry_run(&plans, &cargo_bin, config.runner.prebuild);
    }

    let mut report = MobileRunReport {
        platforms: Vec::with_capacity(plans.len()),
        total_passed: 0,
        total_failed: 0,
        total_flaky_passed: 0,
    };

    for plan in &plans {
        if plan.steps.is_empty() {
            println!(
                "No mobile test steps selected for {} (device={}).",
                plan.platform.as_str(),
                plan.device
            );
            continue;
        }
        let platform_report = execute_platform_plan(
            &ctx,
            &host,
            plan,
            &lock_dir,
            &cargo_bin,
            &config.runner,
            args.fail_fast,
            artifacts_dir.as_deref(),
        )
        .await?;
        report.total_passed += platform_report.passed;
        report.total_failed += platform_report.failed;
        report.total_flaky_passed += platform_report.flaky_passed;
        let platform_failed = platform_report.failed > 0;
        report.platforms.push(platform_report);
        if args.fail_fast && platform_failed {
            break;
        }
    }

    if let Some(report_path) = &args.report_json {
        let resolved = resolve_config_path(&host.root, report_path);
        write_json_report(&resolved, &report)?;
    }
    if let Some(junit_path) = &args.report_junit {
        let resolved = resolve_config_path(&host.root, junit_path);
        write_junit_report(&resolved, &report)?;
    }
    if let Some(html_path) = &args.report_html {
        let resolved = resolve_config_path(&host.root, html_path);
        write_html_report(&resolved, &report)?;
    }

    if report.total_failed > 0 {
        return Err(TaskError::operation(format!(
            "{} mobile test step(s) failed",
            report.total_failed
        )));
    }
    Ok(())
}

fn apply_cli_runner_overrides(
    runner: &mut RunnerConfig,
    host: &CiEnvironment,
    args: &MobileTestArgs,
) -> Result<(), TaskError> {
    if let Some(timeout) = args.step_timeout_seconds {
        runner.step_timeout_seconds = timeout;
    }
    if let Some(retries) = args.retries {
        runner.step_retries = retries;
    }
    if let Some(max_android) = args.max_parallel_android {
        runner.max_parallel_android = max_android;
    }
    if let Some(max_ios) = args.max_parallel_ios {
        runner.max_parallel_ios = max_ios;
    }
    if args.clean_app_container {
        runner.clean_app_container = true;
    }
    if args.no_prebuild {
        runner.prebuild = false;
    }
    if args.skip_preflight || is_env_truthy(host, SKIP_PREFLIGHT_ENV) {
        runner.preflight = false;
    }
    validate_runner_config(runner)
}

fn is_env_truthy(host: &CiEnvironment, key: &str) -> bool {
    host.text(key).is_some_and(|value| {
        matches!(
            value.trim().to_ascii_lowercase().as_str(),
            "1" | "true" | "yes"
        )
    })
}

fn write_json_report(path: &Path, report: &MobileRunReport) -> Result<(), TaskError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| {
            TaskError::operation(format!(
                "Cannot create report directory {}: {error}",
                parent.display()
            ))
        })?;
    }
    let payload = serde_json::to_string_pretty(report).map_err(|error| {
        TaskError::operation(format!("Cannot serialize mobile run report: {error}"))
    })?;
    fs::write(path, payload).map_err(|error| {
        TaskError::operation(format!(
            "Cannot write mobile run report {}: {error}",
            path.display()
        ))
    })
}

fn resolve_config_path(root: &Path, config: &Path) -> PathBuf {
    if config.is_absolute() {
        config.to_path_buf()
    } else {
        root.join(config)
    }
}

fn resolve_lock_dir(runner: &RunnerConfig, host: &CiEnvironment) -> PathBuf {
    if let Some(dir) = &runner.lock_dir {
        return dir.clone();
    }
    if let Some(env_dir) = host.text(LOCK_DIR_ENV) {
        return PathBuf::from(env_dir);
    }
    std::env::temp_dir()
}

fn resolve_cargo_binary(host: &CiEnvironment) -> OsString {
    host.get(CARGO_BIN_ENV)
        .filter(|value| !value.is_empty())
        .or_else(|| host.get("CARGO").filter(|value| !value.is_empty()))
        .unwrap_or_else(|| OsString::from("cargo"))
}

fn resolve_tool_binary(host: &CiEnvironment, env_key: &str, default_name: &str) -> OsString {
    host.get(env_key)
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| OsString::from(default_name))
}

fn parse_platforms(raw: &[String]) -> Result<Vec<MobilePlatform>, TaskError> {
    let mut platforms = Vec::new();
    let mut seen = BTreeSet::new();
    for entry in raw {
        if entry.trim().is_empty() {
            return Err(TaskError::operation("Empty platform name in --platform"));
        }
        let parsed = MobilePlatform::parse(entry)?;
        if seen.insert(parsed) {
            platforms.push(parsed);
        }
    }
    if platforms.is_empty() {
        return Err(TaskError::operation(
            "At least one platform is required for --platform",
        ));
    }
    Ok(platforms)
}

fn print_dry_run(plans: &[PlatformPlan], cargo_bin: &OsStr, prebuild: bool) -> TaskResult {
    for plan in plans {
        println!(
            "Plan: platform={} device={} profile={} lock={}",
            plan.platform.as_str(),
            plan.device,
            plan.profile,
            plan.lock_path.display()
        );
        if plan.steps.is_empty() {
            println!("  (no steps selected)");
            continue;
        }
        if prebuild {
            for target in plan.unique_build_targets() {
                let cmd = target.format_command(cargo_bin, &plan.profile)?;
                println!("  [prebuild {}] {}", target.test_target, cmd);
            }
        }
        for (index, step) in plan.steps.iter().enumerate() {
            let cmd =
                step.format_command(cargo_bin, &plan.device_env, &plan.device, &plan.profile)?;
            println!(
                "  [{}/{}] [{}/{}] {} -> {}",
                index + 1,
                plan.steps.len(),
                plan.platform.as_str(),
                step.suite.as_str(),
                step.component,
                cmd
            );
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
async fn execute_platform_plan(
    ctx: &TaskContext,
    host: &CiEnvironment,
    plan: &PlatformPlan,
    lock_dir: &Path,
    cargo_bin: &OsStr,
    runner: &RunnerConfig,
    fail_fast: bool,
    artifacts_dir: Option<&Path>,
) -> Result<PlatformRunReport, TaskError> {
    let clock = ctx.context().clock();
    let plan_started = clock.now();

    let devices = resolve_pool_devices(ctx, host, plan, runner).await?;

    if runner.preflight {
        for device in &devices {
            run_device_preflight_for_device(ctx, host, plan.platform, device, runner).await?;
        }
    }

    let prebuild_started = clock.now();
    let executables = if runner.prebuild {
        prebuild_plan_targets(ctx, host, plan, cargo_bin, runner.prebuild_line_bytes).await?
    } else {
        BTreeMap::new()
    };
    let prebuild_duration_ms =
        duration_to_millis(clock.now().saturating_duration_since(prebuild_started));

    let poll_interval = Duration::from_millis(runner.lock_poll_millis);
    let lock_timeout = Duration::from_secs(runner.lock_timeout_seconds);
    // Sort lock targets deterministically so concurrent multi-device runs
    // with overlapping device sets never deadlock on lock acquisition order.
    let mut lock_targets: Vec<(&String, PathBuf)> = devices
        .iter()
        .map(|device| (device, device_lock_path(lock_dir, plan.platform, device)))
        .collect();
    lock_targets.sort_by(|left, right| left.1.cmp(&right.1).then_with(|| left.0.cmp(right.0)));
    let mut lock_guards = Vec::with_capacity(lock_targets.len());
    for (device, lock_path) in lock_targets {
        println!(
            "Acquiring device lock for {} ({}): {}",
            plan.platform.as_str(),
            device,
            lock_path.display()
        );
        let guard = acquire_device_lock_async(ctx, &lock_path, poll_interval, lock_timeout).await?;
        lock_guards.push(guard);
    }

    if runner.clean_app_container {
        for device in &devices {
            clean_device_app_container(ctx, host, plan.platform, device, runner).await?;
        }
    }

    let queue: Arc<Mutex<VecDeque<(usize, PlannedStep)>>> = Arc::new(Mutex::new(
        plan.steps
            .iter()
            .cloned()
            .enumerate()
            .collect::<VecDeque<_>>(),
    ));
    let stop_flag = Arc::new(AtomicBool::new(false));
    let executables = Arc::new(executables);
    let total_steps = plan.steps.len();

    let worker_futures = devices.iter().map(|device| {
        let queue = queue.clone();
        let stop_flag = stop_flag.clone();
        let executables = executables.clone();
        let device = device.clone();
        async move {
            let mut local_reports = Vec::new();
            loop {
                if fail_fast && stop_flag.load(Ordering::Acquire) {
                    break;
                }
                let next_item = {
                    let mut guard = queue
                        .lock()
                        .map_err(|_| TaskError::operation("Step queue lock poisoned"))?;
                    guard.pop_front()
                };
                let Some((index, step)) = next_item else {
                    break;
                };
                let executable = executables.get(&step.build_target()).map(PathBuf::as_path);
                let report = run_step_with_retries(
                    ctx,
                    host,
                    plan,
                    &device,
                    &step,
                    index + 1,
                    total_steps,
                    cargo_bin,
                    executable,
                    runner,
                )
                .await?;
                if !report.passed {
                    if let Some(dir) = artifacts_dir {
                        write_failure_bundle(dir, plan.platform.as_str(), &device, &report)?;
                    }
                    if fail_fast {
                        stop_flag.store(true, Ordering::Release);
                    }
                }
                local_reports.push((index, report));
            }
            Ok::<Vec<(usize, StepReport)>, TaskError>(local_reports)
        }
    });

    let worker_results = futures_util::future::try_join_all(worker_futures).await;
    drop(lock_guards);
    let mut indexed_reports: Vec<(usize, StepReport)> =
        worker_results?.into_iter().flatten().collect();
    indexed_reports.sort_by_key(|(index, _)| *index);

    let mut step_reports = Vec::with_capacity(indexed_reports.len());
    let mut passed = 0usize;
    let mut failed = 0usize;
    let mut flaky_passed = 0usize;
    for (_, report) in indexed_reports {
        if report.passed {
            passed += 1;
            if report.attempts > 1 {
                flaky_passed += 1;
            }
        } else {
            failed += 1;
        }
        step_reports.push(report);
    }

    let device_label = devices.join(",");
    let total_duration_ms = duration_to_millis(clock.now().saturating_duration_since(plan_started));
    let platform_report = PlatformRunReport {
        platform: plan.platform.as_str().to_owned(),
        device: device_label,
        profile: plan.profile.clone(),
        prebuild_duration_ms,
        total_duration_ms,
        passed,
        failed,
        flaky_passed,
        steps: step_reports,
    };
    print_summary(&platform_report);
    Ok(platform_report)
}

async fn resolve_pool_devices(
    ctx: &TaskContext,
    host: &CiEnvironment,
    plan: &PlatformPlan,
    runner: &RunnerConfig,
) -> Result<Vec<String>, TaskError> {
    let max_devices = runner.max_parallel_for(plan.platform).max(1);
    if plan.device.contains(',') {
        let mut explicit = Vec::new();
        let mut seen = BTreeSet::new();
        for part in plan.device.split(',') {
            let trimmed = part.trim();
            if !trimmed.is_empty() && seen.insert(trimmed.to_owned()) {
                explicit.push(trimmed.to_owned());
            }
        }
        if explicit.is_empty() {
            return Err(TaskError::operation("Device list cannot be empty"));
        }
        explicit.truncate(max_devices);
        return Ok(explicit);
    }

    if max_devices > 1 {
        if let Ok(mut discovered) = discover_ready_devices(ctx, host, plan.platform, runner).await {
            if !discovered.is_empty() {
                discovered.truncate(max_devices);
                return Ok(discovered);
            }
        }
    }

    Ok(vec![plan.device.clone()])
}

async fn discover_ready_devices(
    ctx: &TaskContext,
    host: &CiEnvironment,
    platform: MobilePlatform,
    runner: &RunnerConfig,
) -> Result<Vec<String>, TaskError> {
    let timeout = Duration::from_secs(runner.preflight_timeout_seconds);
    match platform {
        MobilePlatform::Android => {
            let adb = resolve_tool_binary(host, ADB_BIN_ENV, "adb");
            let cmd = ProcessCommand::new(adb)
                .current_dir(&host.root)
                .args(["devices"]);
            let outcome =
                capture_command_with_timeout(ctx, cmd, timeout, runner.preflight_capture_bytes)
                    .await?;
            if !outcome.passed || outcome.timed_out {
                return Ok(Vec::new());
            }
            Ok(parse_adb_devices_output(&outcome.stdout))
        }
        MobilePlatform::Ios => {
            let xcrun = resolve_tool_binary(host, XCRUN_BIN_ENV, "xcrun");
            let cmd = ProcessCommand::new(xcrun)
                .current_dir(&host.root)
                .args(["simctl", "list", "devices", "booted", "-j"]);
            let outcome =
                capture_command_with_timeout(ctx, cmd, timeout, runner.preflight_capture_bytes)
                    .await?;
            if !outcome.passed || outcome.timed_out {
                return Ok(Vec::new());
            }
            parse_booted_simctl_devices_json(&outcome.stdout)
        }
    }
}

async fn clean_device_app_container(
    ctx: &TaskContext,
    host: &CiEnvironment,
    platform: MobilePlatform,
    device: &str,
    runner: &RunnerConfig,
) -> TaskResult {
    let Some(app_id) = host.text(APP_ID_ENV) else {
        return Ok(());
    };
    let timeout = Duration::from_secs(runner.preflight_timeout_seconds);
    match platform {
        MobilePlatform::Android => {
            let adb = resolve_tool_binary(host, ADB_BIN_ENV, "adb");
            let cmd = ProcessCommand::new(adb)
                .current_dir(&host.root)
                .args(["-s", device, "shell", "pm", "clear", &app_id]);
            let _ = capture_command_with_timeout(ctx, cmd, timeout, runner.preflight_capture_bytes)
                .await?;
        }
        MobilePlatform::Ios => {
            let xcrun = resolve_tool_binary(host, XCRUN_BIN_ENV, "xcrun");
            let cmd = ProcessCommand::new(xcrun).current_dir(&host.root).args([
                "simctl",
                "terminate",
                device,
                &app_id,
            ]);
            let _ = capture_command_with_timeout(ctx, cmd, timeout, runner.preflight_capture_bytes)
                .await?;
        }
    }
    Ok(())
}

async fn run_device_preflight_for_device(
    ctx: &TaskContext,
    host: &CiEnvironment,
    platform: MobilePlatform,
    device: &str,
    runner: &RunnerConfig,
) -> TaskResult {
    let timeout = Duration::from_secs(runner.preflight_timeout_seconds);
    match platform {
        MobilePlatform::Android => {
            let adb = resolve_tool_binary(host, ADB_BIN_ENV, "adb");
            let cmd =
                ProcessCommand::new(adb)
                    .current_dir(&host.root)
                    .args(["-s", device, "get-state"]);
            let outcome =
                capture_command_with_timeout(ctx, cmd, timeout, runner.preflight_capture_bytes)
                    .await?;
            if outcome.timed_out {
                return Err(TaskError::operation(format!(
                    "Android device '{device}' health preflight timed out after {}s. Check 'adb devices' or pass --skip-preflight.",
                    runner.preflight_timeout_seconds
                )));
            }
            if !outcome.passed {
                let detail = outcome.error.unwrap_or_else(|| "adb failed".to_owned());
                return Err(TaskError::operation(format!(
                    "Android device '{device}' failed health preflight ({detail}). Start the emulator or check 'adb devices', or pass --skip-preflight."
                )));
            }
            validate_adb_state_output(device, &outcome.stdout)
        }
        MobilePlatform::Ios => {
            let xcrun = resolve_tool_binary(host, XCRUN_BIN_ENV, "xcrun");
            let cmd = ProcessCommand::new(xcrun)
                .current_dir(&host.root)
                .args(["simctl", "list", "devices", "-j"]);
            let outcome =
                capture_command_with_timeout(ctx, cmd, timeout, runner.preflight_capture_bytes)
                    .await?;
            if outcome.timed_out {
                return Err(TaskError::operation(format!(
                    "iOS simulator '{device}' health preflight timed out after {}s. Check 'xcrun simctl list devices' or pass --skip-preflight.",
                    runner.preflight_timeout_seconds
                )));
            }
            if !outcome.passed {
                let detail = outcome.error.unwrap_or_else(|| "xcrun failed".to_owned());
                return Err(TaskError::operation(format!(
                    "iOS simulator '{device}' failed health preflight ({detail}). Check 'xcrun simctl list devices' or pass --skip-preflight."
                )));
            }
            validate_simctl_devices_json(device, &outcome.stdout)
        }
    }
}

async fn prebuild_plan_targets(
    ctx: &TaskContext,
    host: &CiEnvironment,
    plan: &PlatformPlan,
    cargo_bin: &OsStr,
    max_line_bytes: usize,
) -> Result<BTreeMap<BuildTarget, PathBuf>, TaskError> {
    let targets = plan.unique_build_targets();
    let mut built = BTreeMap::new();
    let task_env = ctx.require::<TaskEnv>()?;

    for target in targets {
        let label = target.format_command(cargo_bin, &plan.profile)?;
        println!(
            "Prebuilding [{}] target '{}': {}",
            plan.platform.as_str(),
            target.test_target,
            label
        );
        let sink = Arc::new(PrebuildArtifactSink::new(
            task_env.output.clone(),
            target.test_target.clone(),
            max_line_bytes,
        ));
        let cmd = ProcessCommand::new(cargo_bin)
            .current_dir(&host.root)
            .args(target.cargo_prebuild_args(&plan.profile));
        ctx.exec_with_output(cmd, sink.clone()).await?;
        if let Some(executable) = sink.executable()? {
            built.insert(target, executable);
        }
    }

    Ok(built)
}

#[allow(clippy::too_many_arguments)]
async fn run_step_with_retries(
    ctx: &TaskContext,
    host: &CiEnvironment,
    plan: &PlatformPlan,
    device: &str,
    step: &PlannedStep,
    step_number: usize,
    total_steps: usize,
    cargo_bin: &OsStr,
    executable: Option<&Path>,
    runner: &RunnerConfig,
) -> Result<StepReport, TaskError> {
    let max_attempts = runner.step_retries.saturating_add(1);
    let step_timeout = Duration::from_secs(runner.step_timeout_seconds);
    let retry_delay = Duration::from_millis(runner.retry_delay_millis);
    let clock = ctx.context().clock();
    let step_started = clock.now();

    let label = match executable {
        Some(bin) => step.format_direct_command(bin, &plan.device_env, device)?,
        None => step.format_command(cargo_bin, &plan.device_env, device, &plan.profile)?,
    };

    let mut attempts = 0u32;
    let mut last_exit_code = None;
    let mut last_timed_out = false;
    let mut last_error = None;
    let mut last_diagnostics = Vec::new();
    let mut passed = false;

    for attempt in 1..=max_attempts {
        attempts = attempt;
        if attempt == 1 {
            println!(
                "[{step_number}/{total_steps}] Running [{}/{}] {} ({device}): {label}",
                plan.platform.as_str(),
                step.suite.as_str(),
                step.component,
            );
        } else {
            println!(
                "[{step_number}/{total_steps}] Retrying [{}/{}] {} ({device}, attempt {attempt}/{max_attempts}): {label}",
                plan.platform.as_str(),
                step.suite.as_str(),
                step.component,
            );
        }

        let cmd = match executable {
            Some(bin) => ProcessCommand::new(bin)
                .current_dir(&host.root)
                .args(step.direct_binary_args())
                .env(&plan.device_env, device),
            None => ProcessCommand::new(cargo_bin)
                .current_dir(&host.root)
                .args(step.cargo_args(&plan.profile))
                .env(&plan.device_env, device),
        };

        let result = run_step_attempt(
            ctx,
            cmd,
            step_timeout,
            runner.diagnostic_tail_lines,
            runner.diagnostic_line_bytes,
        )
        .await?;

        last_exit_code = result.exit_code;
        last_timed_out = result.timed_out;
        last_error = result.error;
        last_diagnostics = result.diagnostic_tail;

        if result.passed {
            passed = true;
            break;
        }

        eprintln!(
            "FAILED [{}/{}] {} ({device}, attempt {attempt}/{max_attempts}): {}",
            plan.platform.as_str(),
            step.suite.as_str(),
            step.component,
            last_error.as_deref().unwrap_or("step failed")
        );

        if attempt < max_attempts && !retry_delay.is_zero() {
            crate::execution::sleep(ctx, retry_delay).await?;
        }
    }

    let duration_ms = duration_to_millis(clock.now().saturating_duration_since(step_started));
    Ok(StepReport {
        component: step.component.clone(),
        suite: step.suite.as_str().to_owned(),
        device: Some(device.to_owned()),
        filter: step.filter.clone(),
        passed,
        attempts,
        exit_code: last_exit_code,
        timed_out: last_timed_out,
        duration_ms,
        error: if passed { None } else { last_error },
        diagnostic_tail: if passed { Vec::new() } else { last_diagnostics },
    })
}

struct AttemptOutcome {
    passed: bool,
    exit_code: Option<i32>,
    timed_out: bool,
    error: Option<String>,
    diagnostic_tail: Vec<String>,
}

async fn run_step_attempt(
    ctx: &TaskContext,
    cmd: ProcessCommand,
    timeout: Duration,
    tail_lines: usize,
    line_bytes: usize,
) -> Result<AttemptOutcome, TaskError> {
    let task_env = ctx.require::<TaskEnv>()?;
    let sink = Arc::new(DiagnosticSink::new(
        task_env.output.clone(),
        tail_lines,
        line_bytes,
    ));
    let clock = ctx.context().clock();
    let deadline = clock
        .now()
        .checked_add(timeout)
        .ok_or_else(|| TaskError::operation("Invalid mobile step deadline"))?;
    let timer = ctx.context().timer();
    let cancel = Cancellation::new();
    let mut child = task_env
        .process
        .run(cmd, sink.clone(), cancel.clone())
        .fuse();
    let mut timer_fut = timer.sleep_until(ctx.context().clone(), deadline).fuse();
    let mut interrupted = ctx.cancellation().cancelled().boxed().fuse();

    let (result, timed_out) = futures_util::select_biased! {
        () = interrupted => {
            cancel.cancel();
            return match child.await {
                Ok(()) | Err(TaskError::Cancelled) => Err(TaskError::Cancelled),
                Err(cleanup) => Err(cleanup),
            };
        }
        () = timer_fut => {
            cancel.cancel();
            (child.await, true)
        }
        result = child => (result, false),
    };

    let diagnostic_tail = sink.take_lines()?;
    if timed_out {
        return Ok(AttemptOutcome {
            passed: false,
            exit_code: None,
            timed_out: true,
            error: Some(format!("Step timed out after {}s", timeout.as_secs())),
            diagnostic_tail,
        });
    }

    match result {
        Ok(()) => Ok(AttemptOutcome {
            passed: true,
            exit_code: Some(0),
            timed_out: false,
            error: None,
            diagnostic_tail: Vec::new(),
        }),
        Err(TaskError::Cancelled) => Err(TaskError::Cancelled),
        Err(TaskError::Exit { code, .. }) => Ok(AttemptOutcome {
            passed: false,
            exit_code: Some(code),
            timed_out: false,
            error: Some(format!("Process exited with status {code}")),
            diagnostic_tail,
        }),
        Err(error) => Ok(AttemptOutcome {
            passed: false,
            exit_code: None,
            timed_out: false,
            error: Some(error.to_string()),
            diagnostic_tail,
        }),
    }
}

struct CapturedCommandOutcome {
    passed: bool,
    timed_out: bool,
    stdout: String,
    error: Option<String>,
}

async fn capture_command_with_timeout(
    ctx: &TaskContext,
    cmd: ProcessCommand,
    timeout: Duration,
    max_capture_bytes: usize,
) -> Result<CapturedCommandOutcome, TaskError> {
    let task_env = ctx.require::<TaskEnv>()?;
    let sink = Arc::new(BoundedStdoutSink::new(
        task_env.output.clone(),
        max_capture_bytes,
    ));
    let clock = ctx.context().clock();
    let deadline = clock
        .now()
        .checked_add(timeout)
        .ok_or_else(|| TaskError::operation("Invalid preflight deadline"))?;
    let timer = ctx.context().timer();
    let cancel = Cancellation::new();
    let mut child = task_env
        .process
        .run(cmd, sink.clone(), cancel.clone())
        .fuse();
    let mut timer_fut = timer.sleep_until(ctx.context().clone(), deadline).fuse();
    let mut interrupted = ctx.cancellation().cancelled().boxed().fuse();

    let (result, timed_out) = futures_util::select_biased! {
        () = interrupted => {
            cancel.cancel();
            return match child.await {
                Ok(()) | Err(TaskError::Cancelled) => Err(TaskError::Cancelled),
                Err(cleanup) => Err(cleanup),
            };
        }
        () = timer_fut => {
            cancel.cancel();
            (child.await, true)
        }
        result = child => (result, false),
    };

    let stdout = sink.stdout_text()?;
    if timed_out {
        return Ok(CapturedCommandOutcome {
            passed: false,
            timed_out: true,
            stdout,
            error: Some(format!("Timed out after {}s", timeout.as_secs())),
        });
    }

    match result {
        Ok(()) => Ok(CapturedCommandOutcome {
            passed: true,
            timed_out: false,
            stdout,
            error: None,
        }),
        Err(TaskError::Cancelled) => Err(TaskError::Cancelled),
        Err(error) => Ok(CapturedCommandOutcome {
            passed: false,
            timed_out: false,
            stdout,
            error: Some(error.to_string()),
        }),
    }
}

struct DiagnosticState {
    pending: [Vec<u8>; 2],
    over_limit: [bool; 2],
    lines: VecDeque<String>,
}

struct DiagnosticSink {
    forward: Arc<dyn TaskOutput>,
    max_lines: usize,
    max_line_bytes: usize,
    state: Mutex<DiagnosticState>,
}

impl DiagnosticSink {
    fn new(forward: Arc<dyn TaskOutput>, max_lines: usize, max_line_bytes: usize) -> Self {
        Self {
            forward,
            max_lines,
            max_line_bytes,
            state: Mutex::new(DiagnosticState {
                pending: [Vec::new(), Vec::new()],
                over_limit: [false, false],
                lines: VecDeque::with_capacity(max_lines),
            }),
        }
    }

    fn consume(&self, stream: OutputStream, bytes: &[u8], finish: bool) -> io::Result<()> {
        if self.max_lines == 0 {
            return Ok(());
        }
        let mut state = self
            .state
            .lock()
            .map_err(|_| io::Error::other("diagnostic sink lock poisoned"))?;
        let slot = usize::from(stream == OutputStream::Stderr);
        for part in bytes.split_inclusive(|byte| *byte == b'\n') {
            let keep = self
                .max_line_bytes
                .saturating_sub(state.pending[slot].len())
                .min(part.len());
            state.pending[slot].extend_from_slice(&part[..keep]);
            state.over_limit[slot] |= keep < part.len();
            if part.ends_with(b"\n") || finish {
                let line = {
                    let raw = String::from_utf8_lossy(&state.pending[slot]);
                    let trimmed = raw.trim_end_matches(['\r', '\n']);
                    if trimmed.is_empty() {
                        None
                    } else if state.over_limit[slot] {
                        Some(format!("{trimmed}..."))
                    } else {
                        Some(trimmed.to_owned())
                    }
                };
                if let Some(line) = line {
                    if state.lines.len() >= self.max_lines {
                        state.lines.pop_front();
                    }
                    state.lines.push_back(line);
                }
                state.pending[slot].clear();
                state.over_limit[slot] = false;
            }
        }
        Ok(())
    }

    fn take_lines(&self) -> Result<Vec<String>, TaskError> {
        self.consume(OutputStream::Stdout, b"\n", true)
            .map_err(TaskError::operation)?;
        self.consume(OutputStream::Stderr, b"\n", true)
            .map_err(TaskError::operation)?;
        let mut state = self
            .state
            .lock()
            .map_err(|_| TaskError::operation("Diagnostic sink lock poisoned"))?;
        Ok(state.lines.drain(..).collect())
    }
}

impl TaskOutput for DiagnosticSink {
    fn write<'a>(&'a self, stream: OutputStream, bytes: &'a [u8]) -> BoxFuture<'a, io::Result<()>> {
        Box::pin(async move {
            self.consume(stream, bytes, false)?;
            self.forward.write(stream, bytes).await
        })
    }

    fn flush(&self) -> BoxFuture<'_, io::Result<()>> {
        Box::pin(async move {
            self.consume(OutputStream::Stdout, b"\n", true)?;
            self.consume(OutputStream::Stderr, b"\n", true)?;
            self.forward.flush().await
        })
    }
}

struct BoundedStdoutSink {
    forward: Arc<dyn TaskOutput>,
    max_bytes: usize,
    stdout: Mutex<Vec<u8>>,
}

impl BoundedStdoutSink {
    fn new(forward: Arc<dyn TaskOutput>, max_bytes: usize) -> Self {
        Self {
            forward,
            max_bytes,
            stdout: Mutex::new(Vec::new()),
        }
    }

    fn stdout_text(&self) -> Result<String, TaskError> {
        let buffer = self
            .stdout
            .lock()
            .map_err(|_| TaskError::operation("Stdout capture lock poisoned"))?;
        Ok(String::from_utf8_lossy(&buffer).into_owned())
    }
}

impl TaskOutput for BoundedStdoutSink {
    fn write<'a>(&'a self, stream: OutputStream, bytes: &'a [u8]) -> BoxFuture<'a, io::Result<()>> {
        Box::pin(async move {
            if stream == OutputStream::Stderr {
                return self.forward.write(stream, bytes).await;
            }
            let mut buffer = self
                .stdout
                .lock()
                .map_err(|_| io::Error::other("stdout capture lock poisoned"))?;
            let remaining = self.max_bytes.saturating_sub(buffer.len());
            if remaining > 0 {
                buffer.extend_from_slice(&bytes[..bytes.len().min(remaining)]);
            }
            Ok(())
        })
    }

    fn flush(&self) -> BoxFuture<'_, io::Result<()>> {
        self.forward.flush()
    }
}

struct PrebuildArtifactState {
    pending: Vec<u8>,
    overflowed: bool,
    executable: Option<PathBuf>,
}

struct PrebuildArtifactSink {
    forward: Arc<dyn TaskOutput>,
    test_target: String,
    max_line_bytes: usize,
    state: Mutex<PrebuildArtifactState>,
}

impl PrebuildArtifactSink {
    fn new(forward: Arc<dyn TaskOutput>, test_target: String, max_line_bytes: usize) -> Self {
        Self {
            forward,
            test_target,
            max_line_bytes,
            state: Mutex::new(PrebuildArtifactState {
                pending: Vec::new(),
                overflowed: false,
                executable: None,
            }),
        }
    }

    fn consume_stdout(&self, bytes: &[u8], finish: bool) -> io::Result<()> {
        let mut state = self
            .state
            .lock()
            .map_err(|_| io::Error::other("prebuild sink lock poisoned"))?;
        for part in bytes.split_inclusive(|byte| *byte == b'\n') {
            if !state.overflowed {
                let remaining = self.max_line_bytes.saturating_sub(state.pending.len());
                if part.len() <= remaining {
                    state.pending.extend_from_slice(part);
                } else {
                    state.overflowed = true;
                    state.pending.clear();
                }
            }
            if part.ends_with(b"\n") || finish {
                if !state.overflowed {
                    let line = String::from_utf8_lossy(&state.pending);
                    if let Some(path) = parse_cargo_artifact_line(&line, &self.test_target) {
                        state.executable = Some(path);
                    }
                }
                state.pending.clear();
                state.overflowed = false;
            }
        }
        Ok(())
    }

    fn executable(&self) -> Result<Option<PathBuf>, TaskError> {
        self.consume_stdout(b"\n", true)
            .map_err(TaskError::operation)?;
        let state = self
            .state
            .lock()
            .map_err(|_| TaskError::operation("Prebuild sink lock poisoned"))?;
        Ok(state.executable.clone())
    }
}

impl TaskOutput for PrebuildArtifactSink {
    fn write<'a>(&'a self, stream: OutputStream, bytes: &'a [u8]) -> BoxFuture<'a, io::Result<()>> {
        Box::pin(async move {
            if stream == OutputStream::Stderr {
                return self.forward.write(stream, bytes).await;
            }
            self.consume_stdout(bytes, false)
        })
    }

    fn flush(&self) -> BoxFuture<'_, io::Result<()>> {
        Box::pin(async move {
            self.consume_stdout(b"\n", true)?;
            self.forward.flush().await
        })
    }
}

fn duration_to_millis(duration: Duration) -> u64 {
    u64::try_from(duration.as_millis()).unwrap_or(u64::MAX)
}

fn print_summary(report: &PlatformRunReport) {
    println!();
    println!(
        "Mobile test summary ({}, device={}):",
        report.platform, report.device
    );
    let width = report
        .steps
        .iter()
        .map(|step| step.component.len())
        .max()
        .unwrap_or(9)
        .max(9);
    println!(
        "{:<width$}  SUITE       STATUS   ATTEMPTS  EXIT  DURATION",
        "COMPONENT"
    );
    for step in &report.steps {
        let status = if step.passed {
            "PASS"
        } else if step.timed_out {
            "TIMEOUT"
        } else {
            "FAIL"
        };
        let exit_display = step
            .exit_code
            .map_or_else(|| "-".to_owned(), |code| code.to_string());
        let duration_secs = Duration::from_millis(step.duration_ms).as_secs_f64();
        println!(
            "{:<width$}  {:<10}  {:<7}  {:<8}  {:<4}  {:.2}s",
            step.component, step.suite, status, step.attempts, exit_display, duration_secs
        );
    }
    if report.flaky_passed > 0 {
        println!(
            "Total: {} passed, {} failed ({} passed on retry)",
            report.passed, report.failed, report.flaky_passed
        );
    } else {
        println!("Total: {} passed, {} failed", report.passed, report.failed);
    }
}

fn open_lock_file(path: &Path) -> Result<File, TaskError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| {
            TaskError::operation(format!(
                "Cannot create lock directory {}: {error}",
                parent.display()
            ))
        })?;
    }
    OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)
        .map_err(|error| {
            TaskError::operation(format!(
                "Cannot open device lock file {}: {error}",
                path.display()
            ))
        })
}

async fn acquire_device_lock_async(
    ctx: &TaskContext,
    path: &Path,
    poll_interval: Duration,
    timeout: Duration,
) -> Result<File, TaskError> {
    let record = DeviceLockRecord::current_process();
    let payload = record.format();
    let mut file = open_lock_file(path)?;
    let clock = ctx.context().clock();
    let deadline = clock.now().checked_add(timeout);

    loop {
        match file.try_lock() {
            Ok(()) => {
                file.set_len(0).map_err(|error| {
                    TaskError::operation(format!(
                        "Cannot truncate device lock file {}: {error}",
                        path.display()
                    ))
                })?;
                file.seek(SeekFrom::Start(0)).map_err(|error| {
                    TaskError::operation(format!(
                        "Cannot seek device lock file {}: {error}",
                        path.display()
                    ))
                })?;
                file.write_all(payload.as_bytes()).map_err(|error| {
                    TaskError::operation(format!(
                        "Cannot write device lock file {}: {error}",
                        path.display()
                    ))
                })?;
                file.flush().map_err(|error| {
                    TaskError::operation(format!(
                        "Cannot flush device lock file {}: {error}",
                        path.display()
                    ))
                })?;
                return Ok(file);
            }
            Err(TryLockError::WouldBlock) => {
                if deadline.is_some_and(|limit| clock.now() >= limit) {
                    let holder_note =
                        inspect_lock_file(path)
                            .ok()
                            .flatten()
                            .map_or_else(String::new, |holder| {
                                let liveness = check_lock_owner_liveness(&holder);
                                format!(
                                    " (held by pid={}, lstart={}, liveness={liveness:?})",
                                    holder.pid,
                                    holder.lstart.as_deref().unwrap_or("unknown")
                                )
                            });
                    return Err(TaskError::operation(format!(
                        "Timed out after {}s waiting for device lock {}{holder_note}",
                        timeout.as_secs(),
                        path.display()
                    )));
                }
                crate::execution::sleep(ctx, poll_interval).await?;
            }
            Err(TryLockError::Error(error)) => {
                return Err(TaskError::operation(format!(
                    "Cannot lock device file {}: {error}",
                    path.display()
                )));
            }
        }
    }
}
