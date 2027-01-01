//! Local supervisor entry point.

use std::error::Error;
use std::io::{self, Write};
use std::path::PathBuf;
use std::sync::Arc;

use clap::Parser;
use foundation_core::valtron;
use foundation_nativeapis::signal::{signal_task, SignalKind};

use crate::supervisor::{ServiceEnv, ServiceSupervisor};
use crate::supervisor_host::{ServiceHostConfig, UnixServiceHost};
use crate::{ManifestView, NetworkProber, RegistrarConfig, SystemCommandRunner};

#[derive(Parser)]
#[command(name = "ewe-registrar supervise")]
struct Args {
    /// Path to the deployment manifest file.
    #[arg(long, env = "EWE_REGISTRAR_MANIFEST")]
    manifest: Option<PathBuf>,
    /// Manifest entry name to supervise when multiple entries have services.
    #[arg(long)]
    entry: Option<String>,
}

/// Run the local supervisor loop until a stop signal arrives.
pub async fn run() -> Result<(), Box<dyn Error + Send + Sync>> {
    let args = Args::parse_from(std::env::args_os().skip(1));
    let defaults = RegistrarConfig::default();
    let manifest = ManifestView::parse_file(
        &args.manifest.unwrap_or(defaults.manifest_path),
        defaults.max_manifest_bytes,
    )?;
    let mut entries = manifest
        .entries
        .into_iter()
        .filter(|entry| !entry.services.is_empty())
        .filter(|entry| args.entry.as_ref().is_none_or(|name| name == &entry.name));
    let entry = entries.next().ok_or("the manifest entry has no services")?;
    if entries.next().is_some() {
        return Err("select the manifest entry with --entry".into());
    }

    let ctx = foundation_core::env::try_host()?;
    let prober = NetworkProber::new(ctx.clone(), Arc::new(SystemCommandRunner), false);
    let host_config = ServiceHostConfig::default();
    let host = UnixServiceHost::new(ctx.clone(), host_config, Arc::new(prober));
    drop(ctx.insert(Arc::new(ServiceEnv {
        host: Arc::new(host),
    })));
    let mut supervisor = ServiceSupervisor::new(ctx.clone(), entry.services)?;
    let (task, bus) = signal_task(ctx.clone())?;
    let signals = bus.subscribe();
    valtron::send(task).map_err(|error| io::Error::other(error.to_string()))?;
    let mut last_report = String::new();

    let operation: Result<(), Box<dyn Error + Send + Sync>> = loop {
        if signals.try_iter().any(|event| {
            matches!(
                event.kind,
                SignalKind::Interrupt | SignalKind::Terminate | SignalKind::Quit
            )
        }) {
            break Ok(());
        }
        if let Err(error) = supervisor.step().await {
            break Err(error.into());
        }
        if let Err(error) = emit_report(&supervisor, &mut last_report) {
            break Err(error.into());
        }
        super::wait(&ctx, host_config.poll_interval, &|| !signals.is_empty()).await;
    };
    let stop = supervisor.shutdown().await;
    emit_report(&supervisor, &mut last_report)?;
    operation?;
    stop?;
    Ok(())
}

fn emit_report(supervisor: &ServiceSupervisor, last_report: &mut String) -> io::Result<()> {
    let report = serde_json::to_string(&supervisor.reports().collect::<Vec<_>>())?;
    if &report != last_report {
        writeln!(io::stdout().lock(), "{report}")?;
        *last_report = report;
    }
    Ok(())
}
