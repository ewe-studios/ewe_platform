//! The process that serves models and manages the host keys.

use foundation_ai_agentrpc::cli;
use foundation_context::Ctx;
use foundation_core::valtron::{block_on_future, valtron};

#[valtron]
fn main() {
    let mut args = std::env::args().skip(1).peekable();
    if matches!(args.peek().map(String::as_str), Some("--help" | "-h")) {
        println!("{}", cli::USAGE);
        return;
    }
    let result = if args.peek().is_some_and(|arg| arg == "serve") {
        let _ = args.next();
        let config = cli::serve::parse(args).unwrap_or_else(|error| usage(&error));
        host_context().and_then(|ctx| serve(config, ctx))
    } else {
        let command = cli::parse(args).unwrap_or_else(|error| usage(&error));
        host_context().and_then(|ctx| {
            let report = block_on_future(async move { cli::run(&command, &ctx).await })?;
            print!("{report}");
            Ok(())
        })
    };
    if let Err(error) = result {
        eprintln!("ai_agentrpc: {error}");
        std::process::exit(1);
    }
}

fn usage<T>(error: &cli::CliError) -> T {
    eprintln!("{error}");
    std::process::exit(2);
}

fn host_context() -> Result<Ctx, Box<dyn std::error::Error>> {
    Ok(foundation_core::env::try_host()?)
}

fn serve(args: cli::serve::ServeArgs, ctx: Ctx) -> Result<(), Box<dyn std::error::Error>> {
    use std::io::{self, Write};

    use foundation_ai_agentrpc::cli::serve::{ServeManifest, MANIFEST_ENV};
    use foundation_ai_agentrpc::host::native::NativeHost;
    use foundation_core::valtron::{execute, StreamIteratorExt};
    use foundation_nativeapis::signal::{signal_task, SignalKind};
    use futures::StreamExt;

    let manifest: ServeManifest = match args.manifest {
        Some(path) => ServeManifest::read_file(&path)?,
        None => serde_json::from_str(&std::env::var(MANIFEST_ENV)?)
            .map_err(|error| format!("invalid service manifest: {error}"))?,
    };
    let config = manifest.host_config(&|name| std::env::var(name).ok(), &ctx)?;
    let (signal_task, _) = signal_task(ctx.clone())?;
    let mut signals = execute(signal_task, None)?.into_next_stream();
    let host = block_on_future(NativeHost::start(config, ctx))?;

    writeln!(io::stdout(), "{}", host.base_url())?;
    block_on_future(async move {
        while let Some(event) = signals.next().await {
            match event.kind {
                SignalKind::Interrupt | SignalKind::Terminate | SignalKind::Quit => break,
                SignalKind::Hangup => {}
            }
        }
    });
    host.graceful_shutdown()?;
    Ok(())
}
