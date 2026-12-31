//! Plan and run serialized mobile acceptance and visual tests per device.

use crate::CiEnvironment;
use clap::Args;
use foundation_tasks::{ProcessCommand, TaskContext, TaskError, TaskResult, TaskSet};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    ffi::{OsStr, OsString},
    fs::{self, File, OpenOptions, TryLockError},
    io::{Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    time::Duration,
};

/// Default path to the mobile test configuration file relative to workspace root.
pub const DEFAULT_CONFIG_PATH: &str = "ci/mobile-tests.yaml";
/// Default wait interval between lock attempts in milliseconds.
pub const DEFAULT_LOCK_POLL_MILLIS: u64 = 25;
/// Default maximum time to wait for a device lock in seconds.
pub const DEFAULT_LOCK_TIMEOUT_SECONDS: u64 = 1800;

const LOCK_DIR_ENV: &str = "EWE_MOBILE_TEST_LOCK_DIR";
const CARGO_BIN_ENV: &str = "EWE_MOBILE_TEST_CARGO_BIN";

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

/// Runner timing and lockfile limits loaded from configuration.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct RunnerConfig {
    /// Interval between exclusive lock retries in milliseconds.
    pub lock_poll_millis: u64,
    /// Maximum wait duration for a device lock in seconds.
    pub lock_timeout_seconds: u64,
    /// Optional directory that stores per-device lock files.
    pub lock_dir: Option<PathBuf>,
}

impl Default for RunnerConfig {
    fn default() -> Self {
        Self {
            lock_poll_millis: DEFAULT_LOCK_POLL_MILLIS,
            lock_timeout_seconds: DEFAULT_LOCK_TIMEOUT_SECONDS,
            lock_dir: None,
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
}

/// Parsed and validated mobile test configuration from `ci/mobile-tests.yaml`.
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct MobileTestsConfig {
    /// Runner lock and timing settings.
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
        if self.runner.lock_poll_millis == 0 {
            return Err(TaskError::operation(
                "runner.lock_poll_millis must be greater than zero",
            ));
        }
        if self.runner.lock_timeout_seconds == 0 {
            return Err(TaskError::operation(
                "runner.lock_timeout_seconds must be greater than zero",
            ));
        }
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
                    steps.push(PlannedStep {
                        component: component.clone(),
                        suite,
                        package: suite_cfg.package.clone(),
                        test_target: suite_cfg.test.clone(),
                        features: suite_cfg.features.clone(),
                        filter,
                        extra_args: suite_cfg.extra_args.clone(),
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

/// Single `cargo test` invocation in a serialized mobile test plan.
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

    /// Format the shell-safe command line for logs and `--dry-run`.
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
}

struct StepOutcome {
    component: String,
    suite: MobileSuite,
    passed: bool,
    duration: Duration,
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

async fn run_task(ctx: TaskContext, args: MobileTestArgs) -> TaskResult {
    let host = ctx.require::<CiEnvironment>()?;
    let config_path = resolve_config_path(&host.root, &args.config);
    let config = MobileTestsConfig::from_path(&config_path)?;
    let platforms = parse_platforms(&args.platform)?;
    let suite = SuiteSelection::parse(&args.suite)?;
    let lock_dir = resolve_lock_dir(&config.runner, &host);

    let request = PlanRequest {
        platforms,
        group: args.group,
        components: args.components,
        suite,
        device: args.device,
        profile: args.profile,
        filter: args.filter,
        lock_dir,
    };
    let plans = config.build_plan(&request)?;
    let cargo_bin = resolve_cargo_binary(&host);

    if args.dry_run {
        return print_dry_run(&plans, &cargo_bin);
    }

    let poll_interval = Duration::from_millis(config.runner.lock_poll_millis);
    let lock_timeout = Duration::from_secs(config.runner.lock_timeout_seconds);
    let mut total_failures = 0usize;

    for plan in &plans {
        if plan.steps.is_empty() {
            println!(
                "No mobile test steps selected for {} (device={}).",
                plan.platform.as_str(),
                plan.device
            );
            continue;
        }
        let failures = execute_platform_plan(
            &ctx,
            &host,
            plan,
            &cargo_bin,
            poll_interval,
            lock_timeout,
            args.fail_fast,
        )
        .await?;
        total_failures += failures;
        if args.fail_fast && failures > 0 {
            break;
        }
    }

    if total_failures > 0 {
        return Err(TaskError::operation(format!(
            "{total_failures} mobile test step(s) failed"
        )));
    }
    Ok(())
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

fn print_dry_run(plans: &[PlatformPlan], cargo_bin: &OsStr) -> TaskResult {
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

async fn execute_platform_plan(
    ctx: &TaskContext,
    host: &CiEnvironment,
    plan: &PlatformPlan,
    cargo_bin: &OsStr,
    poll_interval: Duration,
    lock_timeout: Duration,
    fail_fast: bool,
) -> Result<usize, TaskError> {
    println!(
        "Acquiring device lock for {} ({}): {}",
        plan.platform.as_str(),
        plan.device,
        plan.lock_path.display()
    );
    let lock_guard =
        acquire_device_lock_async(ctx, &plan.lock_path, poll_interval, lock_timeout).await?;

    let mut outcomes = Vec::with_capacity(plan.steps.len());
    let mut failures = 0usize;
    let clock = ctx.context().clock();

    for (index, step) in plan.steps.iter().enumerate() {
        let label =
            step.format_command(cargo_bin, &plan.device_env, &plan.device, &plan.profile)?;
        println!(
            "[{}/{}] Running [{}/{}] {}: {}",
            index + 1,
            plan.steps.len(),
            plan.platform.as_str(),
            step.suite.as_str(),
            step.component,
            label
        );
        let cmd = ProcessCommand::new(cargo_bin)
            .current_dir(&host.root)
            .args(step.cargo_args(&plan.profile))
            .env(&plan.device_env, &plan.device);
        let started = clock.now();
        let result = ctx.exec(cmd).await;
        let elapsed = clock.now().saturating_duration_since(started);

        match result {
            Ok(()) => {
                outcomes.push(StepOutcome {
                    component: step.component.clone(),
                    suite: step.suite,
                    passed: true,
                    duration: elapsed,
                });
            }
            Err(TaskError::Cancelled) => {
                drop(lock_guard);
                return Err(TaskError::Cancelled);
            }
            Err(error) => {
                eprintln!(
                    "FAILED [{}/{}] {}: {error}",
                    plan.platform.as_str(),
                    step.suite.as_str(),
                    step.component
                );
                failures += 1;
                outcomes.push(StepOutcome {
                    component: step.component.clone(),
                    suite: step.suite,
                    passed: false,
                    duration: elapsed,
                });
                if fail_fast {
                    break;
                }
            }
        }
    }

    drop(lock_guard);
    print_summary(plan, &outcomes);
    Ok(failures)
}

fn print_summary(plan: &PlatformPlan, outcomes: &[StepOutcome]) {
    println!();
    println!(
        "Mobile test summary ({}, device={}):",
        plan.platform.as_str(),
        plan.device
    );
    let width = outcomes
        .iter()
        .map(|outcome| outcome.component.len())
        .max()
        .unwrap_or(9)
        .max(9);
    println!("{:<width$}  SUITE       STATUS  DURATION", "COMPONENT");
    let mut passed = 0usize;
    let mut failed = 0usize;
    for outcome in outcomes {
        let status = if outcome.passed {
            passed += 1;
            "PASS"
        } else {
            failed += 1;
            "FAIL"
        };
        println!(
            "{:<width$}  {:<10}  {:<6}  {:.2}s",
            outcome.component,
            outcome.suite.as_str(),
            status,
            outcome.duration.as_secs_f64()
        );
    }
    println!("Total: {passed} passed, {failed} failed");
}

async fn acquire_device_lock_async(
    ctx: &TaskContext,
    path: &Path,
    poll_interval: Duration,
    timeout: Duration,
) -> Result<File, TaskError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| {
            TaskError::operation(format!(
                "Cannot create lock directory {}: {error}",
                parent.display()
            ))
        })?;
    }
    let mut file = OpenOptions::new()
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
        })?;

    let clock = ctx.context().clock();
    let deadline = clock.now().checked_add(timeout);

    loop {
        match file.try_lock() {
            Ok(()) => {
                let _ = file.set_len(0);
                let _ = file.seek(SeekFrom::Start(0));
                let _ = writeln!(file, "pid={}", std::process::id());
                let _ = file.flush();
                return Ok(file);
            }
            Err(TryLockError::WouldBlock) => {
                if deadline.is_some_and(|limit| clock.now() >= limit) {
                    return Err(TaskError::operation(format!(
                        "Timed out after {}s waiting for device lock {}",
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
