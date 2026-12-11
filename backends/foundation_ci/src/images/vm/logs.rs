//! Collect the host and guest logs without retaining their bodies in memory.
use super::{
    connection::{command, Connection},
    state, Guest,
};
use crate::{workspace::capture_to, CiEnvironment};
use clap::Args;
use foundation_tasks::{
    OutputStream, ProcessCommand, TaskContext, TaskEnv, TaskError, TaskResult, TaskSet,
};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

const BOOT_SCREEN: &str = r#"
set -eu
test -S /run/shm/monitor.sock || exit 44
scratch=$(mktemp -d)
frame="$scratch/boot.ppm"
trap 'rm -f -- "$frame"; rmdir -- "$scratch"' EXIT
{ printf 'screendump %s\n' "$frame"; sleep "$1"; } |
    timeout "$1" nc -U /run/shm/monitor.sock >/dev/null 2>&1 || true
test -s "$frame" || exit 44
test "$(wc -c < "$frame")" -le "$2" || exit 65
test "$(head -c 2 "$frame")" = P6 || exit 65
cat -- "$frame"
"#;

#[derive(Args)]
struct Logs {
    #[command(flatten)]
    connection: Connection,
    #[arg(long, default_value = "pi-vm")]
    name: String,
    #[arg(long)]
    out: PathBuf,
    /// Capture a screen only when SSH fails on an isolated Windows test guest.
    #[arg(long)]
    boot_screen: bool,
    /// Maximum time in seconds for the monitor to capture the screen.
    #[arg(long, default_value_t = 4, value_parser = clap::value_parser!(u32).range(1..))]
    boot_screen_seconds: u32,
    /// Maximum bytes stored for the boot screen.
    #[arg(long, default_value_t = 8 * 1024 * 1024, value_parser = clap::value_parser!(u64).range(1..))]
    boot_screen_bytes: u64,
}

async fn store(
    ctx: &TaskContext,
    dir: &Path,
    name: &str,
    cmd: ProcessCommand,
    combine: bool,
) -> TaskResult {
    let file = tempfile::NamedTempFile::new_in(dir).map_err(TaskError::operation)?;
    capture_to(
        ctx,
        cmd,
        file.reopen().map_err(TaskError::operation)?,
        combine,
    )
    .await?;
    file.persist(dir.join(name)).map_err(TaskError::operation)?;
    Ok(())
}

async fn run(ctx: TaskContext, args: Logs) -> TaskResult {
    let out = ctx.require::<CiEnvironment>()?.root.join(args.out);
    fs::create_dir_all(&out).map_err(TaskError::operation)?;
    let (id, _) = state(&ctx, &args.name)
        .await?
        .ok_or_else(|| TaskError::operation(format!("Missing guest container {}", args.name)))?;
    store(
        &ctx,
        &out,
        "container.log",
        ProcessCommand::new("docker").args(["logs", &id]),
        true,
    )
    .await?;
    let paths = match args.connection.os {
        Guest::Windows => [
            "C:/OEM/status/provision.log",
            "C:/OEM/status/versions.txt",
            "C:/actions-runner/runner.log",
        ],
        Guest::Macos => [
            "/tmp/platform-images-provision.log",
            "/usr/local/platform-images/status/versions.txt",
            "/usr/local/actions-runner/runner.log",
        ],
    };
    for (source, name) in paths
        .into_iter()
        .zip(["provision.log", "versions.txt", "runner.log"])
    {
        let probe = match args.connection.os {
            Guest::Windows => format!(
                "$ErrorActionPreference = 'Stop'; if (!(Test-Path -LiteralPath '{source}')) {{ exit 44 }}; $file = [IO.File]::OpenRead('{source}'); try {{ $file.CopyTo([Console]::OpenStandardOutput()) }} finally {{ $file.Dispose() }}"
            ),
            Guest::Macos => {
                format!("if [ ! -e '{source}' ]; then exit 44; fi; exec cat '{source}'")
            }
        };
        match store(
            &ctx,
            &out,
            name,
            command(&ctx, &args.connection, &probe)?,
            false,
        )
        .await
        {
            Ok(()) => {}
            Err(TaskError::Exit { code: 44, .. }) => {
                match fs::remove_file(out.join(name)) {
                    Ok(()) => {}
                    Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                    Err(error) => return Err(TaskError::operation(error)),
                }
                ctx.require::<TaskEnv>()?
                    .output
                    .write(
                        OutputStream::Stdout,
                        format!("(no {source} in the VM)\n").as_bytes(),
                    )
                    .await
                    .map_err(TaskError::operation)?;
            }
            Err(error @ TaskError::Exit { code: 255, .. })
                if args.boot_screen && matches!(args.connection.os, Guest::Windows) =>
            {
                let screen = ProcessCommand::new("docker")
                    .args(["exec", &id, "sh", "-c", BOOT_SCREEN, "boot-screen"])
                    .arg(args.boot_screen_seconds.to_string())
                    .arg(args.boot_screen_bytes.to_string());
                if let Err(capture_error) =
                    store(&ctx, &out, "boot-screen.ppm", screen, false).await
                {
                    if let Ok(env) = ctx.require::<TaskEnv>() {
                        let _ = env
                            .output
                            .write(
                                OutputStream::Stderr,
                                format!("Windows boot screen unavailable ({capture_error})\n")
                                    .as_bytes(),
                            )
                            .await;
                    }
                }
                return Err(error);
            }
            Err(error) => return Err(error),
        }
    }
    Ok(())
}

pub(super) fn register(set: &mut TaskSet) -> TaskResult {
    set.add("vm-logs", "Collect host and guest diagnostic files", run)
}
