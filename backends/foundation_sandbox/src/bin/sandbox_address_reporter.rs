//! Run the native sandbox address reporter from its manifest.

use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;
use foundation_context::Ctx;
use foundation_core::env::{self, Env};
use foundation_sandbox::address_reporter::service::{run_service, ServiceFiles};

#[derive(Parser)]
#[command(
    name = "sandbox-address-reporter",
    about = "Report a changing public address"
)]
struct Args {
    /// Path to the reporter manifest.
    #[arg(long)]
    manifest: PathBuf,
    /// Path for the last confirmed address. Defaults to the manifest with a state.toml extension.
    #[arg(long)]
    state: Option<PathBuf>,
}

fn main() -> ExitCode {
    let args = Args::parse();
    let state = args
        .state
        .unwrap_or_else(|| args.manifest.with_extension("state.toml"));
    let ctx = Ctx::host();
    let Ok(env) = env::system(&ctx) else {
        eprintln!("sandbox-address-reporter: the reporter effects are not available");
        return ExitCode::FAILURE;
    };
    let Ok(directory) = std::env::current_dir() else {
        eprintln!("sandbox-address-reporter: cannot locate the current directory");
        return ExitCode::FAILURE;
    };
    let Ok(files) = foundation_nativeapis::native::vfs::NativeFs::for_host(directory) else {
        eprintln!("sandbox-address-reporter: cannot open the host file system");
        return ExitCode::FAILURE;
    };
    ctx.store(files);
    report(ctx, env, args.manifest, state)
}

#[foundation_core::valtron::valtron(ctx = ctx.clone(), env = env, tracing = "warn")]
async fn report(ctx: Ctx, env: Env, manifest: PathBuf, state: PathBuf) -> ExitCode {
    use foundation_nativeapis::native::vfs::NativeFs;

    let Some(files) = ctx.get::<NativeFs>() else {
        eprintln!("sandbox-address-reporter: cannot open the host file system");
        return ExitCode::FAILURE;
    };
    let files = match ServiceFiles::open(&files, &manifest, &state).await {
        Ok(files) => files,
        Err(error) => {
            eprintln!("sandbox-address-reporter: {error}");
            return ExitCode::FAILURE;
        }
    };
    match run_service(&ctx, files).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("sandbox-address-reporter: {error}");
            ExitCode::FAILURE
        }
    }
}
