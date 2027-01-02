//! Command Line Interface (CLI) for `ewe-installer`.
//!
//! `apply` runs a manifest. `plan` prints the planned changes.
//! `render-bootstrap` prints the release bootstrap script.

use std::path::PathBuf;

use clap::{Parser, Subcommand};
use foundation_core::valtron::valtron;

use crate::{
    BootstrapInput, BootstrapScript, Deployed, EntryOutcome, FieldError, InstallContext,
    InstallError, Installer, InstallerConfig, Manifest, PlannedStep,
};

/// Exit code for a bad manifest or a lock error.
const EXIT_USAGE: u8 = 2;
/// Exit code when one or more manifest entries fail.
const EXIT_ENTRY_FAILED: u8 = 1;

/// Top-level command-line parser for `ewe-installer`.
#[derive(Debug, Parser)]
#[command(
    name = "ewe-installer",
    about = "Install and start the entries of a spec 78 manifest"
)]
pub struct Cli {
    /// Selected subcommand.
    #[command(subcommand)]
    pub command: Command,
}

/// Supported subcommands for `ewe-installer`.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Apply every entry of a manifest and print the report.
    Apply(ManifestArgs),
    /// Print what `apply` would do without making changes.
    Plan(ManifestArgs),
    /// Print a bootstrap script for a `BootstrapInput` JavaScript Object Notation (JSON) file.
    RenderBootstrap(RenderArgs),
}

/// Shared flags for `apply` and `plan`.
#[derive(Debug, clap::Args)]
pub struct ManifestArgs {
    /// Path to the manifest file.
    #[arg(long, default_value = "/etc/ewe/manifest.toml")]
    pub manifest: PathBuf,
    /// Override the install record directory.
    #[arg(long)]
    pub state_dir: Option<PathBuf>,
    /// Override the downloaded-file directory.
    #[arg(long)]
    pub artifact_dir: Option<PathBuf>,
    /// Override the root of the version directories.
    #[arg(long)]
    pub install_root: Option<PathBuf>,
    /// Override the systemd unit directory.
    #[arg(long)]
    pub systemd_unit_dir: Option<PathBuf>,
}

impl ManifestArgs {
    /// Build an installer configuration with any command-line overrides applied.
    #[must_use]
    pub fn config(&self) -> InstallerConfig {
        let mut config = InstallerConfig::default();
        if let Some(value) = &self.state_dir {
            config.state_dir.clone_from(value);
        }
        if let Some(value) = &self.artifact_dir {
            config.artifact_dir.clone_from(value);
        }
        if let Some(value) = &self.install_root {
            config.install_root.clone_from(value);
        }
        if let Some(value) = &self.systemd_unit_dir {
            config.systemd_unit_dir.clone_from(value);
        }
        config
    }
}

/// Flags for `render-bootstrap`.
#[derive(Debug, clap::Args)]
pub struct RenderArgs {
    /// Path to the `BootstrapInput` JSON file.
    #[arg(long)]
    pub input: PathBuf,
}

/// Run the `ewe-installer` command-line process.
#[valtron]
pub async fn run_main() {
    let cli = Cli::parse();
    let code = match cli.command {
        Command::Apply(args) => apply(args).await,
        Command::Plan(args) => plan(args).await,
        Command::RenderBootstrap(args) => render_bootstrap(&args),
    };
    std::process::exit(i32::from(code));
}

/// Execute the `apply` subcommand and return its process exit code.
pub async fn apply(args: ManifestArgs) -> u8 {
    let config = args.config();
    let manifest = match Manifest::parse_file(&args.manifest, config.max_manifest_bytes) {
        Ok(manifest) => manifest,
        Err(error) => {
            eprintln!("ewe-installer: {error}");
            return EXIT_USAGE;
        }
    };
    let ctx = match InstallContext::host(config) {
        Ok(ctx) => ctx,
        Err(error) => {
            eprintln!("ewe-installer: {error}");
            return EXIT_USAGE;
        }
    };
    let installer = Installer::with_defaults(ctx.config().clone());
    match installer.run(&manifest, &ctx).await {
        Ok(report) => {
            for entry in &report.entries {
                println!("{}", show_outcome(entry));
            }
            if report.has_failures() {
                EXIT_ENTRY_FAILED
            } else {
                0
            }
        }
        Err(error) => {
            eprintln!("ewe-installer: {error}");
            EXIT_USAGE
        }
    }
}

/// Execute the `plan` subcommand and return its process exit code.
pub async fn plan(args: ManifestArgs) -> u8 {
    let config = args.config();
    let manifest = match Manifest::parse_file(&args.manifest, config.max_manifest_bytes) {
        Ok(manifest) => manifest,
        Err(error) => {
            eprintln!("ewe-installer: {error}");
            return EXIT_USAGE;
        }
    };
    let ctx = match InstallContext::host(config) {
        Ok(ctx) => ctx,
        Err(error) => {
            eprintln!("ewe-installer: {error}");
            return EXIT_USAGE;
        }
    };
    let installer = Installer::with_defaults(ctx.config().clone());
    match installer.plan(&manifest, &ctx).await {
        Ok(steps) => {
            for step in steps {
                println!("{}", show_step(&step));
            }
            0
        }
        Err(error) => {
            eprintln!("ewe-installer: {error}");
            EXIT_USAGE
        }
    }
}

/// Execute the `render-bootstrap` subcommand and return its process exit code.
#[must_use]
pub fn render_bootstrap(args: &RenderArgs) -> u8 {
    let input = match read_bootstrap_input(&args.input) {
        Ok(input) => input,
        Err(error) => {
            eprintln!("ewe-installer: {error}");
            return EXIT_USAGE;
        }
    };
    match BootstrapScript::render(&input) {
        Ok(script) => {
            print!("{script}");
            0
        }
        Err(error) => {
            eprintln!("ewe-installer: {error}");
            EXIT_USAGE
        }
    }
}

fn read_bootstrap_input(path: &std::path::Path) -> Result<BootstrapInput, InstallError> {
    let metadata = std::fs::metadata(path).map_err(|err| InstallError::ManifestIo {
        path: path.display().to_string(),
        reason: err.to_string(),
    })?;
    let limit = InstallerConfig::default().max_manifest_bytes;
    if metadata.len() > limit {
        return Err(InstallError::ManifestTooLarge {
            size: metadata.len(),
            max: limit,
        });
    }
    let text = std::fs::read_to_string(path).map_err(|err| InstallError::ManifestIo {
        path: path.display().to_string(),
        reason: err.to_string(),
    })?;
    serde_json::from_str(&text).map_err(|err| {
        InstallError::Parse(vec![FieldError::new(
            "/",
            format!("the bootstrap input is not valid JSON: {err}"),
        )])
    })
}

fn show_outcome(outcome: &EntryOutcome) -> String {
    match outcome {
        EntryOutcome::Applied {
            name,
            version,
            deployed,
        } => format!("applied {name} {version} ({})", show_deployed(deployed)),
        EntryOutcome::Unchanged { name, version } => {
            format!("unchanged {name} {version}")
        }
        EntryOutcome::Failed { name, error, kept } => match kept {
            Some(kept) => format!("failed {name}: {error} (kept {kept})"),
            None => format!("failed {name}: {error}"),
        },
    }
}

fn show_deployed(deployed: &Deployed) -> String {
    match deployed {
        Deployed::Systemd { unit, .. } => format!("systemd unit {unit}"),
        Deployed::Container { name, .. } => {
            format!("container {name}")
        }
        Deployed::Installed { artifact } => {
            format!("installed {}", artifact.class())
        }
    }
}

fn show_step(step: &PlannedStep) -> String {
    match step {
        PlannedStep::Install { name, version } => format!("install {name} {version}"),
        PlannedStep::Upgrade { name, from, to } => format!("upgrade {name} {from} -> {to}"),
        PlannedStep::Unchanged { name } => format!("unchanged {name}"),
    }
}
