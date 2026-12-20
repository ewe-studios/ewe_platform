//! Select the authentication tests that own the live key service resources.

use std::{
    io,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

use clap::{Args, ValueEnum};
use foundation_tasks::{
    OutputStream, ProcessCommand, TaskContext, TaskEnv, TaskError, TaskOutput, TaskResult, TaskSet,
};
use futures_util::future::BoxFuture;

use crate::CiEnvironment;

const AWS_TEST: &str = "aws_live::aws_live_seals_opens_refuses_a_wrong_key_and_cleans_up";
const GCP_TEST: &str = "gcp_live::gcp_live_seals_opens_refuses_a_wrong_key_and_cleans_up";
const AWS_PROOF: &str = "AWS live key service verification passed.";
const GCP_PROOF: &str = "Google Cloud live key service verification passed.";
const AWS_RECOVERY_TEST: &str = "aws_live::retry_aws_live_cleanup";
const GCP_RECOVERY_TEST: &str = "gcp_live::retry_gcp_live_cleanup";
const AWS_RECOVERY_PROOF: &str = "AWS live key service cleanup passed.";
const GCP_RECOVERY_PROOF: &str = "GCP live key service cleanup passed.";
const RECOVERY_DIR: &str = "EWE_KMS_RECOVERY_DIR";
const LIVE_PROVIDER: &str = "EWE_KMS_RUN_LIVE";
const CLI_CREDENTIALS: &str = "EWE_KMS_USE_CLI_CREDENTIALS";

#[derive(Clone, Copy, ValueEnum)]
enum Provider {
    Aws,
    Gcp,
    Both,
}

#[derive(Args)]
struct LiveKms {
    /// Which provider tests to run.
    #[arg(long, value_enum, default_value = "both")]
    provider: Provider,
    /// AWS region. Defaults to `AWS_REGION`, then `AWS_DEFAULT_REGION`.
    #[arg(long)]
    region: Option<String>,
    /// Google Cloud project. Defaults to `GCP_PROJECT`.
    #[arg(long)]
    project: Option<String>,
    /// Google Cloud location. Defaults to `GCP_LOCATION` or global.
    #[arg(long)]
    location: Option<String>,
    /// Allow the selected test to use the provider's configured command-line credentials.
    #[arg(long)]
    cli_credentials: bool,
    /// Retry cleanup from this original private state directory. Select one provider.
    #[arg(long)]
    recover: Option<PathBuf>,
}

pub(super) fn register(set: &mut TaskSet) -> TaskResult {
    set.add("live-kms", "Run the selected live key service tests", run)?;
    set.expose("live-kms", &["live-kms"])
}

/// Match one whole test name in Cargo's standard output.
struct ExpectedLine {
    expected: String,
    forward: Arc<dyn TaskOutput>,
    state: Mutex<Listing>,
}

#[derive(Default)]
struct Listing {
    line: Vec<u8>,
    matches: usize,
}

impl ExpectedLine {
    fn new(expected: String, forward: Arc<dyn TaskOutput>) -> Self {
        Self {
            expected,
            forward,
            state: Mutex::default(),
        }
    }

    fn found(&self) -> io::Result<bool> {
        let state = self
            .state
            .lock()
            .map_err(|_| io::Error::other("test listing lock failed"))?;
        Ok(state.matches
            + usize::from(
                state.line.strip_suffix(b"\r").unwrap_or(&state.line) == self.expected.as_bytes(),
            )
            == 1)
    }
}

impl TaskOutput for ExpectedLine {
    fn write<'a>(&'a self, stream: OutputStream, bytes: &'a [u8]) -> BoxFuture<'a, io::Result<()>> {
        Box::pin(async move {
            if stream == OutputStream::Stdout {
                let mut state = self
                    .state
                    .lock()
                    .map_err(|_| io::Error::other("test listing lock failed"))?;
                // Keep one extra byte so a longer line cannot match after truncation.
                let limit = self.expected.len() + b"\r\n".len() + 1;
                for part in bytes.split_inclusive(|byte| *byte == b'\n') {
                    let take = limit.saturating_sub(state.line.len()).min(part.len());
                    state.line.extend_from_slice(&part[..take]);
                    if part.ends_with(b"\n") {
                        state.matches += usize::from(
                            state
                                .line
                                .strip_suffix(b"\n")
                                .map(|line| line.strip_suffix(b"\r").unwrap_or(line))
                                == Some(self.expected.as_bytes()),
                        );
                        state.line.clear();
                    }
                }
            }
            self.forward.write(stream, bytes).await
        })
    }

    fn flush(&self) -> BoxFuture<'_, io::Result<()>> {
        self.forward.flush()
    }
}

fn cargo_test(host: &CiEnvironment, feature: &str, name: &str) -> ProcessCommand {
    ProcessCommand::new("cargo")
        .args([
            "test",
            "--locked",
            "--profile",
            "uat",
            "-p",
            "foundation_auth",
            "--features",
        ])
        .arg(format!("testing {feature}"))
        .args(["--test", "kms_tests", name, "--", "--exact"])
        .current_dir(&host.root)
}

fn resolve(flag: Option<String>, host: &CiEnvironment, vars: &[&str]) -> Option<String> {
    flag.filter(|value| !value.trim().is_empty()).or_else(|| {
        vars.iter()
            .find_map(|key| host.text(key).filter(|value| !value.trim().is_empty()))
    })
}

fn has_value(host: &CiEnvironment, name: &str) -> bool {
    host.get(name)
        .as_deref()
        .and_then(std::ffi::OsStr::to_str)
        .is_some_and(|value| !value.trim().is_empty())
}

async fn run(ctx: TaskContext, args: LiveKms) -> TaskResult {
    let host = ctx.require::<CiEnvironment>()?;
    let recovery = args.recover.as_ref();
    if let Some(path) = recovery {
        if !cfg!(unix) || !path.is_absolute() || matches!(args.provider, Provider::Both) {
            return Err(TaskError::operation(
                "Recovery requires Unix, an absolute original directory, and one provider.",
            ));
        }
    }
    let mut selections = Vec::new();
    if matches!(args.provider, Provider::Aws | Provider::Both) {
        let access_key = has_value(&host, "AWS_ACCESS_KEY_ID");
        let secret_key = has_value(&host, "AWS_SECRET_ACCESS_KEY");
        if access_key != secret_key || (!access_key && !args.cli_credentials) {
            return Err(TaskError::operation(
                "AWS test did not run. Set AWS_ACCESS_KEY_ID and AWS_SECRET_ACCESS_KEY, or allow configured CLI credentials.",
            ));
        }
        let region = resolve(args.region, &host, &["AWS_REGION", "AWS_DEFAULT_REGION"])
            .ok_or_else(|| {
                TaskError::operation("AWS test did not run. Set AWS_REGION or --region.")
            })?;
        let (name, proof) = if recovery.is_some() {
            (AWS_RECOVERY_TEST, AWS_RECOVERY_PROOF)
        } else {
            (AWS_TEST, AWS_PROOF)
        };
        selections.push((
            "aws",
            name,
            proof,
            cargo_test(&host, "kms-aws", name).env("AWS_REGION", region),
        ));
    }
    if matches!(args.provider, Provider::Gcp | Provider::Both) {
        let token = has_value(&host, "GCP_ACCESS_TOKEN");
        if !token && !args.cli_credentials {
            return Err(TaskError::operation(
                "Google Cloud test did not run. Set GCP_ACCESS_TOKEN or allow configured CLI credentials.",
            ));
        }
        let project = resolve(args.project, &host, &["GCP_PROJECT"]).ok_or_else(|| {
            TaskError::operation("Google Cloud test did not run. Set GCP_PROJECT or --project.")
        })?;
        let location = resolve(args.location, &host, &["GCP_LOCATION"]);
        let grpc = recovery
            .and_then(|path| path.file_name())
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.starts_with("ewe-live-gcp-kms-grpc-"));
        if grpc && (location.is_none() || !has_value(&host, "GCP_KEY_RING") || !token) {
            return Err(TaskError::operation(
                "Google Cloud gRPC recovery requires the original location, GCP_KEY_RING, and GCP_ACCESS_TOKEN.",
            ));
        }
        let location = location.unwrap_or_else(|| "global".into());
        let (name, proof) = if recovery.is_some() {
            (GCP_RECOVERY_TEST, GCP_RECOVERY_PROOF)
        } else {
            (GCP_TEST, GCP_PROOF)
        };
        selections.push((
            "gcp",
            name,
            proof,
            cargo_test(&host, "kms-gcp", name)
                .env("GCP_PROJECT", project)
                .env("GCP_LOCATION", location),
        ));
    }

    run_selected(
        &ctx,
        selections,
        recovery.map(PathBuf::as_path),
        args.cli_credentials,
    )
    .await
}

type SelectedTest = (&'static str, &'static str, &'static str, ProcessCommand);

async fn run_selected(
    ctx: &TaskContext,
    selections: Vec<SelectedTest>,
    recovery: Option<&Path>,
    cli_credentials: bool,
) -> TaskResult {
    // List every test before any of the test bodies can run.
    let output = ctx.require::<TaskEnv>()?.output.clone();
    for (_, name, _, command) in &selections {
        let listing = Arc::new(ExpectedLine::new(format!("{name}: test"), output.clone()));
        ctx.exec_with_output(
            command
                .clone()
                .env_remove(LIVE_PROVIDER)
                .env_remove(CLI_CREDENTIALS)
                .env_remove(RECOVERY_DIR)
                .arg("--list"),
            listing.clone(),
        )
        .await?;
        if !listing.found().map_err(TaskError::operation)? {
            return Err(TaskError::operation(format!(
                "Live key service tests did not run. The selected features did not list {name} exactly once."
            )));
        }
    }

    let mut outcome = Ok(());
    for (provider, name, proof, command) in selections {
        let output_check = Arc::new(ExpectedLine::new(proof.into(), output.clone()));
        let command = command.arg("--nocapture");
        let mut command = if let Some(path) = recovery {
            command
                .env_remove(LIVE_PROVIDER)
                .env(RECOVERY_DIR, path.as_os_str())
                .arg("--ignored")
        } else {
            command
                .env_remove(RECOVERY_DIR)
                .env(LIVE_PROVIDER, provider)
        };
        if cli_credentials {
            command = command.env(CLI_CREDENTIALS, "1");
        } else {
            command = command.env_remove(CLI_CREDENTIALS);
        }
        let result = ctx
            .exec_with_output(command, output_check.clone())
            .await
            .and_then(|()| {
                if output_check.found().map_err(TaskError::operation)? {
                    Ok(())
                } else {
                    Err(TaskError::operation(format!(
                        "The selected test {name} reported no completed live verification."
                    )))
                }
            });
        if matches!(result, Err(TaskError::Cancelled)) {
            return result;
        }
        outcome = outcome.and(result);
    }
    outcome
}
