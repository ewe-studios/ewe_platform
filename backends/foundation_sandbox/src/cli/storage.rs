//! Bind the configured native storage directories to the verified host.

use std::io::{BufRead, IsTerminal, Write};
use std::path::PathBuf;

use clap::Args;
use foundation_context::Ctx;
use foundation_storage::DeploymentStore;

use crate::host_client::HostIdentity;
use crate::native::storage::{NativeDeploymentManager, NativeStorageMigration};

/// Open both native roots before a command uses either one.
pub(super) async fn open(ctx: &Ctx) -> crate::shared::error::SandboxResult<()> {
    let pair = NativeDeploymentManager::from_ctx(ctx)?.open().await?;
    let mut host = crate::shared::host::SandboxHost::from_ctx(ctx)?;
    let config = std::sync::Arc::make_mut(&mut host.config);
    config.state_dir = pair.state_files().root().to_path_buf();
    config.cache_dir = pair.cache_files().root().to_path_buf();
    ctx.store(host);
    ctx.store(pair.key().clone());
    ctx.store(pair);
    Ok(())
}

/// Confirm the existing native storage directories once.
#[derive(Debug, Args)]
pub struct MigrateArgs {
    /// Show the verified host and paths without binding existing data.
    #[arg(long, conflicts_with_all = ["host_id", "enrollment_id", "state_dir", "cache_dir"])]
    show: bool,
    /// Confirm the displayed registry identity.
    #[arg(long, requires_all = ["state_dir", "cache_dir"])]
    host_id: Option<HostIdentity>,
    /// Confirm the displayed enrollment identity if it differs from the registry identity.
    #[arg(long, requires = "host_id")]
    enrollment_id: Option<HostIdentity>,
    /// Confirm the displayed canonical state directory.
    #[arg(long, requires_all = ["host_id", "cache_dir"])]
    state_dir: Option<PathBuf>,
    /// Confirm the displayed canonical cache directory.
    #[arg(long, requires_all = ["host_id", "state_dir"])]
    cache_dir: Option<PathBuf>,
}

pub(super) async fn migrate(ctx: &Ctx, args: MigrateArgs) -> i32 {
    match migrate_storage(ctx, args).await {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("ewe_sandbox: {error}");
            super::sandbox::EXIT_FAILURE
        }
    }
}

async fn migrate_storage(ctx: &Ctx, args: MigrateArgs) -> Result<(), String> {
    let manager = NativeDeploymentManager::from_ctx(ctx).map_err(|error| error.to_string())?;
    let Some(approval) = manager
        .migration()
        .await
        .map_err(|error| error.to_string())?
    else {
        if args.host_id.is_some() {
            let existing = manager
                .existing_binding()
                .await
                .map_err(|error| error.to_string())?
                .ok_or("no native storage binding accepts these confirmations")?;
            confirm(args, &existing).await?;
            println!("These native storage directories are already bound.");
        } else {
            println!("No existing unbound native storage requires migration.");
        }
        return Ok(());
    };

    println!("Registry identity: {}", approval.identity());
    if let Some(enrollment) = approval.enrollment_identity() {
        println!("Enrollment identity: {enrollment}");
    }
    println!("State directory: {}", approval.state_dir().display());
    println!("Cache directory: {}", approval.cache_dir().display());
    if args.show {
        return Ok(());
    }

    confirm(args, &approval).await?;
    manager
        .migrate(&approval)
        .await
        .map_err(|error| error.to_string())?;
    println!("Native storage is bound. Existing records and files remain in place.");
    Ok(())
}

async fn confirm(args: MigrateArgs, approval: &NativeStorageMigration) -> Result<(), String> {
    let distinct = approval
        .enrollment_identity()
        .filter(|enrollment| *enrollment != approval.identity());
    match (args.host_id, args.state_dir, args.cache_dir) {
        (Some(identity), Some(state), Some(cache))
            if &identity == approval.identity()
                && state.as_path() == approval.state_dir()
                && cache.as_path() == approval.cache_dir() =>
        {
            if distinct.is_some() && args.enrollment_id.as_ref() != distinct
                || args.enrollment_id.is_some()
                    && args.enrollment_id.as_ref() != approval.enrollment_identity()
            {
                return Err("confirm the displayed enrollment identity with --enrollment-id".into());
            }
            Ok(())
        }
        (None, None, None) if std::io::stdin().is_terminal() => {
            let challenge = distinct.map_or_else(
                || "yes".to_owned(),
                |enrollment| format!("{} {enrollment}", approval.identity()),
            );
            prompt(challenge).await
        }
        (None, None, None) if distinct.is_some() => Err(
            "confirm the displayed values with --host-id, --enrollment-id, --state-dir, and --cache-dir".into(),
        ),
        (None, None, None) => {
            Err("confirm the displayed values with --host-id, --state-dir, and --cache-dir".into())
        }
        _ => Err("the supplied registry identity and paths must match the displayed values".into()),
    }
}

async fn prompt(challenge: String) -> Result<(), String> {
    let (send, receive) = futures::channel::oneshot::channel();
    foundation_core::valtron::run_background_job(move || {
        let answer = (|| -> std::io::Result<bool> {
            use std::io::{self, Read};
            eprint!("Bind these directories to this host? Type {challenge} to confirm: ");
            io::stderr().flush()?;
            let mut line = String::new();
            let limit = (challenge.len() + 2) as u64;
            io::stdin().lock().take(limit).read_line(&mut line)?;
            Ok(line
                .strip_suffix('\n')
                .is_some_and(|value| value.strip_suffix('\r').unwrap_or(value) == challenge))
        })();
        drop(send.send(answer));
    })
    .map_err(|error| error.to_string())?;
    if receive
        .await
        .map_err(|error| error.to_string())?
        .map_err(|error| error.to_string())?
    {
        Ok(())
    } else {
        Err("native storage migration was not confirmed".into())
    }
}
