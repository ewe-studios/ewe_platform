//! Command Line Interface (CLI) entry point for `ewe-registrar`.
//!
//! One binary runs in host mode or container mode.
//! This module builds the host side effects: context, process runner,
//! Docker client, and signal handlers.

use std::sync::Arc;
use std::time::Duration;

use foundation_context::Ctx;
use foundation_core::valtron;
use foundation_core::valtron::valtron;
use foundation_deployment_docker::DockerClient;
use foundation_nativeapis::signal::{signal_task, SignalKind};

use crate::{
    CgroupMetrics, CommandRunner, CompositeMetrics, DiscoverySet, DockerContainerApi,
    DockerDiscovery, DockerMetrics, Reconciler, RegistrarConfig, RegistrarContext, RegistrarError,
    RegistrationClient, SystemCommandRunner, SystemdDiscovery, UnavailableDocker,
};

#[cfg(unix)]
mod supervise;

/// Exit code for bad configuration or an enrollment error.
const EXIT_USAGE: u8 = 2;
/// Exit code when a newer sidecar replaces this session.
const EXIT_SUPERSEDED: u8 = 3;

/// Run the `ewe-registrar` command-line process.
#[valtron]
pub async fn run_main() {
    if std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "supervise")
    {
        #[cfg(unix)]
        match supervise::run().await {
            Ok(()) => return,
            Err(error) => eprintln!("ewe-registrar: {error}"),
        }
        #[cfg(not(unix))]
        eprintln!("ewe-registrar: local supervision requires a Unix host");
        std::process::exit(i32::from(EXIT_USAGE));
    }
    let config = match RegistrarConfig::from_args(std::env::args_os()) {
        Ok(config) => config,
        Err(error) => {
            eprintln!("ewe-registrar: {error}");
            std::process::exit(i32::from(EXIT_USAGE));
        }
    };
    let code = run(config).await;
    std::process::exit(i32::from(code));
}

#[allow(
    clippy::too_many_lines,
    reason = "the host entry wires every part once, in start-up order"
)]
async fn run(config: RegistrarConfig) -> u8 {
    let ctx = match foundation_core::env::try_host() {
        Ok(ctx) => ctx,
        Err(error) => {
            eprintln!("ewe-registrar: cannot install the host Env: {error}");
            return EXIT_USAGE;
        }
    };
    let config = Arc::new(config);
    let client = match RegistrationClient::connect(&config, &ctx).await {
        Ok(client) => Arc::new(client),
        Err(error) => {
            eprintln!("ewe-registrar: {error}");
            return EXIT_USAGE;
        }
    };
    let commands: Arc<dyn CommandRunner> = Arc::new(SystemCommandRunner);
    let docker = DockerClient::connect_with_defaults().ok().map(Arc::new);
    let context = RegistrarContext::new(
        ctx.clone(),
        Arc::clone(&config),
        Arc::clone(&commands),
        docker.clone(),
    );

    let systemd = SystemdDiscovery::host().unwrap_or_else(|error| {
        tracing::warn!(%error, "systemd discovery needs /proc/stat; the host has no systemd");
        SystemdDiscovery::with_boot_time(0)
    });
    let docker_discovery: Arc<dyn crate::discovery::docker::ContainerApi> = match &docker {
        Some(client) => Arc::new(DockerContainerApi::new(Arc::clone(client))),
        None => Arc::new(UnavailableDocker),
    };
    let discovery = DiscoverySet::new(
        Arc::new(systemd),
        Arc::new(DockerDiscovery::new(
            docker_discovery,
            config.docker_network.clone(),
        )),
    );
    let prober = crate::host_prober(ctx.clone(), Arc::clone(&commands), &config);
    let metrics = CompositeMetrics::new(
        Some(Arc::new(CgroupMetrics::host())),
        docker.as_ref().map(|client| {
            Arc::new(DockerMetrics::new(Arc::new(DockerContainerApi::new(
                Arc::clone(client),
            ))))
        }),
    );
    let mut reconciler = Reconciler::new(
        context,
        Arc::new(discovery),
        prober,
        Arc::new(metrics),
        client,
    );

    let (signal_task, bus) = match signal_task(ctx.clone()) {
        Ok(pair) => pair,
        Err(error) => {
            eprintln!("ewe-registrar: cannot install the signal handlers: {error}");
            return EXIT_USAGE;
        }
    };
    if let Err(error) = valtron::send(signal_task) {
        eprintln!("ewe-registrar: cannot start the signal task: {error}");
        return EXIT_USAGE;
    }
    let signals = bus.subscribe();

    loop {
        let mut stop = false;
        let mut reload = false;
        while let Some(event) = signals.try_iter().next() {
            match event.kind {
                SignalKind::Hangup => reload = true,
                SignalKind::Interrupt | SignalKind::Terminate | SignalKind::Quit => stop = true,
            }
        }
        if reload {
            tracing::info!("SIGHUP: reading the manifest again");
            reconciler.reload(true);
        }
        if stop {
            break;
        }
        match reconciler.step().await {
            Ok(()) => {}
            Err(RegistrarError::Superseded(host_id)) => {
                eprintln!(
                    "ewe-registrar: another sidecar owns host_id {host_id}; this process stops"
                );
                return EXIT_SUPERSEDED;
            }
            Err(error) => {
                tracing::warn!(%error, "reconcile step failed; retrying with backoff");
                let delay = reconciler.retry_delay();
                wait(&ctx, delay, &|| !signals.is_empty()).await;
                continue;
            }
        }
        let interval = reconciler.report_interval();
        wait(&ctx, interval, &|| !signals.is_empty()).await;
        if let Some(event) = signals.try_iter().next() {
            match event.kind {
                SignalKind::Hangup => {
                    reconciler.reload(true);
                }
                SignalKind::Interrupt | SignalKind::Terminate | SignalKind::Quit => break,
            }
        }
    }

    if let Err(error) = reconciler.shutdown().await {
        tracing::warn!(%error, "deregister at stop failed");
    }
    0
}

/// Wait for `total` in short slices so a signal ends the wait quickly.
///
/// The signal stays in the queue for the caller to read.
async fn wait(ctx: &Ctx, total: Duration, has_signal: &(dyn Fn() -> bool + Send + Sync)) {
    let slice = Duration::from_millis(100);
    let mut waited = Duration::ZERO;
    while waited < total {
        if has_signal() {
            return;
        }
        let step = slice.min(total.saturating_sub(waited));
        foundation_core::valtron::sleep_async(step, ctx).await;
        waited += step;
    }
}
