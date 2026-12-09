//! Select a process role before starting its runtime.

use clap::{CommandFactory, FromArgMatches, Parser, Subcommand};
#[cfg(feature = "control")]
use foundation_sandbox::cli::sandbox::{SandboxCli, SandboxCommand};
#[cfg(all(feature = "slave", target_os = "linux"))]
use foundation_sandbox::cli::slave::{run_process, unpack_child, SlaveCli};

#[derive(Parser)]
#[command(name = "agent_sandbox", about = "Create sandboxes and run commands")]
struct Cli {
    #[command(subcommand)]
    command: Role,
}

#[derive(Subcommand)]
enum Role {
    #[cfg(feature = "control")]
    #[command(flatten)]
    Host(Box<SandboxCommand>),
    /// Serve commands and files inside a sandbox.
    #[cfg(all(feature = "slave", target_os = "linux"))]
    #[command(hide = true)]
    Slave(SlaveCli),
    /// Run or check the libkrun process.
    #[cfg(all(
        feature = "libkrun-runner",
        any(target_os = "linux", target_os = "macos")
    ))]
    #[command(hide = true)]
    Krun(KrunArgs),
    /// Run or check a Firecracker network helper.
    #[cfg(all(feature = "firecracker", target_os = "linux"))]
    #[command(name = "fc_net", hide = true)]
    FcNet(foundation_sandbox::native::firecracker_network::HelperCli),
}

#[cfg(all(
    feature = "libkrun-runner",
    any(target_os = "linux", target_os = "macos")
))]
#[derive(clap::Args)]
struct KrunArgs {
    /// The path of the runner configuration.
    #[arg(required_unless_present = "probe", conflicts_with = "probe")]
    config: Option<std::path::PathBuf>,
    /// Probe the required libkrun symbols.
    #[arg(long)]
    probe: bool,
    /// Use this libkrun library for the probe.
    #[arg(long, requires = "probe")]
    libkrun: Option<std::path::PathBuf>,
}

/// Select the command before starting its runtime. Return its process exit code.
pub fn run() -> i32 {
    #[cfg(all(feature = "slave", target_os = "linux"))]
    {
        let args: Vec<_> = std::env::args_os().take(4).collect();
        if foundation_sandbox::cli::slave::is_kernel_init(
            args.first().and_then(|arg| arg.to_str()),
            foundation_sandbox::native::slave::sys::getpid(),
        ) {
            // Linux can pass extra kernel arguments to its first process.
            // That process always serves the guest.
            return run_process(SlaveCli::parse_from(["/init"]));
        }
        if let Some(code) = unpack_child(&args) {
            return code;
        }
    }

    let matches = Cli::command().get_matches();
    #[cfg(feature = "installer")]
    if let Some(args) = matches.subcommand_matches("install") {
        return host_command(HostCommand::Install(args.clone()));
    }
    #[cfg(feature = "deploy-cloudflare-cli")]
    if let Some(args) = matches.subcommand_matches("deploy") {
        return host_command(HostCommand::Deploy(args.clone()));
    }
    match Cli::from_arg_matches(&matches)
        .unwrap_or_else(|error| error.exit())
        .command
    {
        #[cfg(feature = "control")]
        Role::Host(command) => host_command(HostCommand::Sandbox(command)),
        #[cfg(all(feature = "slave", target_os = "linux"))]
        Role::Slave(args) => run_process(args),
        #[cfg(all(
            feature = "libkrun-runner",
            any(target_os = "linux", target_os = "macos")
        ))]
        Role::Krun(args) => run_krun(args.config, args.libkrun.as_deref()),
        #[cfg(all(feature = "firecracker", target_os = "linux"))]
        Role::FcNet(args) => foundation_sandbox::native::firecracker_network::run_cli(args),
    }
}

#[cfg(all(
    feature = "libkrun-runner",
    any(target_os = "linux", target_os = "macos")
))]
fn run_krun(config: Option<std::path::PathBuf>, library: Option<&std::path::Path>) -> i32 {
    use foundation_sandbox::native::{host::native_host_file_system, libkrun::runner};

    let Some(config) = config else {
        return runner::probe_library(library);
    };
    let ctx = foundation_context::Ctx::host();
    let files = match native_host_file_system() {
        Ok(files) => files,
        Err(error) => {
            eprintln!("agent_sandbox krun: {error}");
            return 64;
        }
    };
    let env = match foundation_core::env::system(&ctx) {
        Ok(env) => env,
        Err(error) => {
            eprintln!("agent_sandbox krun: {error}");
            return 70;
        }
    };
    ctx.store(files);
    match prepare_krun(ctx, env, config) {
        Ok(guest) => guest.run(),
        Err((code, error)) => {
            eprintln!("agent_sandbox krun: {error}");
            code
        }
    }
}

#[cfg(all(
    feature = "libkrun-runner",
    any(target_os = "linux", target_os = "macos")
))]
#[foundation_core::valtron::valtron(ctx = ctx.clone(), env = env)]
async fn prepare_krun(
    ctx: foundation_context::Ctx,
    env: foundation_core::env::Env,
    config: std::path::PathBuf,
) -> Result<foundation_sandbox::native::libkrun::runner::PreparedGuest, (i32, String)> {
    let files = ctx
        .get::<foundation_nativeapis::native::vfs::NativeFs>()
        .ok_or_else(|| (70, "the host file system is unavailable".into()))?;
    foundation_sandbox::native::libkrun::runner::prepare(&files, &config).await
}

#[cfg(feature = "control")]
enum HostCommand {
    Sandbox(Box<SandboxCommand>),
    #[cfg(feature = "installer")]
    Install(clap::ArgMatches),
    #[cfg(feature = "deploy-cloudflare-cli")]
    Deploy(clap::ArgMatches),
}

#[cfg(feature = "control")]
fn host_command(command: HostCommand) -> i32 {
    use foundation_context::Ctx;
    use foundation_sandbox::shared::host::{HostConfig, SandboxHost};

    let ctx = Ctx::host();
    let env = match foundation_core::env::system(&ctx) {
        Ok(env) => env,
        Err(error) => {
            eprintln!("agent_sandbox: the environment is not available: {error}");
            return 125;
        }
    };
    let Ok(executable) = std::env::current_exe() else {
        eprintln!("agent_sandbox: the program path is not known");
        return 125;
    };
    let Some(directory) = executable.parent() else {
        eprintln!("agent_sandbox: the program directory is not known");
        return 125;
    };
    let native_fs = match foundation_sandbox::native::host::native_host_file_system() {
        Ok(fs) => fs,
        Err(error) => {
            eprintln!("agent_sandbox: {error}");
            return 125;
        }
    };
    let fs = foundation_nativeapis::shared::vfs::dynfs::DynFs::from_async(native_fs.clone());
    ctx.store(native_fs);
    let config = HostConfig::discover(&fs, |name| std::env::var(name).ok(), directory);
    ctx.store(SandboxHost::native(config));
    ctx.store(fs.clone());
    #[cfg(feature = "native-lan")]
    ctx.store(
        foundation_sandbox::native::local_tls::LocalTlsRoot::discover(|name| {
            std::env::var(name).ok()
        }),
    );
    #[cfg(feature = "deploy-cloudflare-cli")]
    ctx.store(foundation_sandbox::cli::hosts::HostRegistryRoot::discover(
        &fs,
        |name| std::env::var(name).ok(),
    ));
    #[cfg(feature = "deploy-cloudflare-cli")]
    if std::env::args_os().next().is_some_and(|invocation| {
        std::path::Path::new(&invocation).file_stem() == Some(std::ffi::OsStr::new("ewe_sandbox"))
    }) {
        ctx.store(foundation_sandbox::cli::sandbox::NamedRoutes);
    }
    #[cfg(feature = "installer")]
    if matches!(&command, HostCommand::Install(_)) {
        ctx.store(foundation_tasks::TaskEnv::native(&ctx));
    }
    #[cfg(feature = "deploy-cloudflare-cli")]
    if matches!(&command, HostCommand::Deploy(_)) {
        ctx.store(foundation_tasks::TaskEnv::native(&ctx));
    }
    run_host(ctx, env, command)
}

#[cfg(feature = "control")]
#[foundation_core::valtron::valtron(ctx = ctx.clone(), env = env)]
async fn run_host(
    ctx: foundation_context::Ctx,
    env: foundation_core::env::Env,
    command: HostCommand,
) -> i32 {
    match command {
        HostCommand::Sandbox(command) => {
            foundation_sandbox::cli::sandbox::run(ctx, SandboxCli { command: *command }).await
        }
        #[cfg(feature = "installer")]
        HostCommand::Install(args) => run_install(ctx, args).await,
        #[cfg(feature = "deploy-cloudflare-cli")]
        HostCommand::Deploy(args) => {
            if args.subcommand().is_none() {
                match foundation_sandbox::cli::deploy::workload_storage(&ctx).await {
                    Ok(filesystem) => ctx.store(filesystem),
                    Err(error) => {
                        eprintln!("ewe_sandbox: {error}");
                        return 125;
                    }
                }
            }
            run_task(
                ctx,
                "deploy",
                foundation_sandbox::cli::deploy::task_set,
                args,
            )
            .await
        }
    }
}

#[cfg(feature = "installer")]
async fn run_install(ctx: foundation_context::Ctx, args: clap::ArgMatches) -> i32 {
    run_task(
        ctx,
        "install",
        foundation_sandbox::cli::install::task_set,
        args,
    )
    .await
}

#[cfg(any(feature = "installer", feature = "deploy-cloudflare-cli"))]
async fn run_task(
    ctx: foundation_context::Ctx,
    name: &'static str,
    register: fn() -> Result<foundation_tasks::TaskSet, foundation_tasks::TaskError>,
    args: clap::ArgMatches,
) -> i32 {
    use foundation_tasks::TaskRunner;

    let result = async {
        let mut runner =
            TaskRunner::new(ctx, vec![]).with_name("agent_sandbox", "Manage sandboxes");
        runner.register(register()?)?;
        runner.run_direct_matches(&[name], args).await
    }
    .await;
    match result {
        Ok(()) => 0,
        Err(error) => {
            eprintln!("agent_sandbox {error}");
            i32::from(error.exit_code())
        }
    }
}
