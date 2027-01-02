//! The `ai_agentrpc` command line.
//!
//! WHY: the operator seals the clear-text key files of the first version and
//! rotates keys before or after a host start. Both actions need a process
//! entry point, not only a library call.
//!
//! WHAT: [`Command`], [`KeysArgs`], [`parse`] and [`run`].
//!
//! HOW: the parser takes the arguments after the program name. The binary
//! `ai_agentrpc` builds a host [`Ctx`] and blocks on [`run`].

use std::path::PathBuf;

#[cfg(feature = "multi")]
pub mod serve;

use foundation_context::Ctx;

use crate::keys::{self, KekConfig, KeysCommand, KeysReport};

/// A parsed `ai_agentrpc` command.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// `ai_agentrpc keys ...`.
    Keys(KeysArgs),
}

/// The arguments of `ai_agentrpc keys ...`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeysArgs {
    /// The subcommand.
    pub command: KeysCommand,
    /// The state directory that holds the key records.
    pub state_dir: PathBuf,
    /// A key encryption key (KEK) in this file. `None`: the default source
    /// order of the native host.
    pub kek_file: Option<PathBuf>,
    /// The KEKs that can still open old blobs. `rotate-kek` only.
    pub previous_kek_files: Vec<PathBuf>,
}

/// Why the arguments do not form a command.
#[derive(Debug, Clone, PartialEq, Eq, derive_more::Display, derive_more::Error)]
#[display("{_0}")]
pub struct CliError(#[error(not(source))] String);

/// The commands and options printed by the top-level help flags.
pub const USAGE: &str = "usage: ai_agentrpc serve [--manifest <file>]\n\
    usage: ai_agentrpc keys migrate [--manifest <file>] [--state-dir <dir>] [--kek-file <file>]\n\
    usage: ai_agentrpc keys <rotate|rotate-kek> --state-dir <dir> \
    [--kek-file <file>] [--previous-kek-file <file>]...";

impl CliError {
    fn usage() -> Self {
        Self(USAGE.to_string())
    }
}

/// Parse the arguments after the program name.
///
/// # Errors
/// [`CliError`] for an unknown command or a missing value.
pub fn parse<I: IntoIterator<Item = String>>(args: I) -> Result<Command, CliError> {
    let mut args = args.into_iter();
    let first = args.next().ok_or_else(CliError::usage)?;
    if first != "keys" {
        return Err(CliError(format!(
            "unknown command {first:?}; {}",
            CliError::usage()
        )));
    }
    let subcommand = args.next().ok_or_else(CliError::usage)?;
    let command = match subcommand.as_str() {
        "migrate" => KeysCommand::Migrate,
        "rotate" => KeysCommand::RotateKey,
        "rotate-kek" => KeysCommand::RotateKek,
        other => {
            return Err(CliError(format!(
                "unknown keys subcommand {other:?}; {}",
                CliError::usage()
            )))
        }
    };

    #[cfg(feature = "multi")]
    let mut manifest = None;
    let mut state_dir = None;
    let mut kek_file = None;
    let mut previous_kek_files = Vec::new();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            #[cfg(feature = "multi")]
            "--manifest" if command == KeysCommand::Migrate => {
                manifest = Some(PathBuf::from(value(&mut args, "--manifest")?));
            }
            "--state-dir" => state_dir = Some(PathBuf::from(value(&mut args, "--state-dir")?)),
            "--kek-file" => kek_file = Some(PathBuf::from(value(&mut args, "--kek-file")?)),
            "--previous-kek-file" => {
                previous_kek_files.push(PathBuf::from(value(&mut args, "--previous-kek-file")?));
            }
            other => {
                return Err(CliError(format!(
                    "unknown argument {other:?}; {}",
                    CliError::usage()
                )))
            }
        }
    }
    #[cfg(feature = "multi")]
    if let Some(path) = manifest {
        let manifest = serve::ServeManifest::read_file(&path)?;
        state_dir = state_dir.or(Some(manifest.state_dir));
        kek_file = kek_file.or(manifest.kek_file);
    }
    let state_dir = state_dir
        .ok_or_else(|| CliError(format!("--state-dir is required; {}", CliError::usage())))?;
    Ok(Command::Keys(KeysArgs {
        command,
        state_dir,
        kek_file,
        previous_kek_files,
    }))
}

fn value<I: Iterator<Item = String>>(args: &mut I, flag: &str) -> Result<String, CliError> {
    args.next()
        .ok_or_else(|| CliError(format!("{flag} needs a value")))
}

/// Run a key command and return a terminal report.
///
/// # Errors
/// Returns a key store error when the requested operation fails.
pub async fn run(
    command: &Command,
    ctx: &Ctx,
) -> Result<KeysReport, foundation_auth::keystore::KeyStoreError> {
    match command {
        Command::Keys(args) => run_keys(args, ctx).await,
    }
}

/// Run the `keys` subcommand.
///
/// # Errors
/// [`foundation_auth::keystore::KeyStoreError`] variants.
pub async fn run_keys(
    args: &KeysArgs,
    ctx: &Ctx,
) -> Result<KeysReport, foundation_auth::keystore::KeyStoreError> {
    let current = args
        .kek_file
        .clone()
        .map(|path| KekConfig::SecretFile { path });
    match args.command {
        KeysCommand::Migrate => keys::migrate(&args.state_dir, current.as_ref(), ctx).await,
        KeysCommand::RotateKey => {
            keys::rotate_signing_key(&args.state_dir, current.as_ref(), ctx).await
        }
        KeysCommand::RotateKek => {
            let previous: Vec<KekConfig> = args
                .previous_kek_files
                .iter()
                .cloned()
                .map(|path| KekConfig::SecretFile { path })
                .collect();
            keys::rotate_kek(&args.state_dir, current.as_ref(), &previous, ctx).await
        }
    }
}

/// Run the native `ewe_agentrpc` command-line process.
#[cfg(feature = "multi")]
pub fn run_main() {
    let _pool = foundation_core::valtron::initialize_pool(42, None);
    let mut args = std::env::args().skip(1).peekable();
    if matches!(args.peek().map(String::as_str), Some("--help" | "-h")) {
        println!("{USAGE}");
        return;
    }
    let result = if args.peek().is_some_and(|arg| arg == "serve") {
        let _ = args.next();
        let config = serve::parse(args).unwrap_or_else(|error| usage(&error));
        host_context().and_then(|ctx| run_serve(config, ctx))
    } else {
        let command = parse(args).unwrap_or_else(|error| usage(&error));
        host_context().and_then(|ctx| {
            let report =
                foundation_core::valtron::block_on_future(async move { run(&command, &ctx).await })?;
            print!("{report}");
            Ok(())
        })
    };
    if let Err(error) = result {
        eprintln!("ai_agentrpc: {error}");
        std::process::exit(1);
    }
}

#[cfg(feature = "multi")]
fn usage<T>(error: &CliError) -> T {
    eprintln!("{error}");
    std::process::exit(2);
}

#[cfg(feature = "multi")]
fn host_context() -> Result<Ctx, Box<dyn std::error::Error>> {
    Ok(foundation_core::env::try_host()?)
}

#[cfg(feature = "multi")]
fn run_serve(args: serve::ServeArgs, ctx: Ctx) -> Result<(), Box<dyn std::error::Error>> {
    use std::io::{self, Write};

    use foundation_core::valtron::{block_on_future, execute, StreamIteratorExt};
    use foundation_nativeapis::signal::{signal_task, SignalKind};
    use futures::StreamExt;

    use crate::host::native::NativeHost;

    let manifest: serve::ServeManifest = match args.manifest {
        Some(path) => serve::ServeManifest::read_file(&path)?,
        None => serde_json::from_str(&std::env::var(serve::MANIFEST_ENV)?)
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
