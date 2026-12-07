//! Select a process role before starting its runtime.

use clap::{Parser, Subcommand};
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
    Host(SandboxCommand),
    /// Serve commands and files inside a sandbox.
    #[cfg(all(feature = "slave", target_os = "linux"))]
    Slave(SlaveCli),
    /// Run or check the libkrun process.
    #[cfg(all(
        feature = "libkrun-runner",
        any(target_os = "linux", target_os = "macos")
    ))]
    Krun(KrunArgs),
    /// Run or check a Firecracker network helper.
    #[cfg(all(feature = "firecracker", target_os = "linux"))]
    #[command(name = "fc_net")]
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

    match Cli::parse().command {
        #[cfg(feature = "control")]
        Role::Host(command) => host_command(command),
        #[cfg(all(feature = "slave", target_os = "linux"))]
        Role::Slave(args) => run_process(args),
        #[cfg(all(
            feature = "libkrun-runner",
            any(target_os = "linux", target_os = "macos")
        ))]
        Role::Krun(args) => foundation_sandbox::native::libkrun::runner::run(
            args.config.as_deref(),
            args.libkrun.as_deref(),
        ),
        #[cfg(all(feature = "firecracker", target_os = "linux"))]
        Role::FcNet(args) => foundation_sandbox::native::firecracker_network::run_cli(args),
    }
}

#[cfg(feature = "control")]
fn host_command(command: SandboxCommand) -> i32 {
    use foundation_context::Ctx;
    use foundation_sandbox::shared::host::{HostConfig, SandboxHost};

    let ctx = Ctx::host();
    let env = match foundation_core::env::system(&ctx) {
        Ok(env) => env,
        Err(error) => {
            eprintln!("agent-sandbox: the environment is not available: {error}");
            return 125;
        }
    };
    let Ok(executable) = std::env::current_exe() else {
        eprintln!("agent-sandbox: the program path is not known");
        return 125;
    };
    let Some(directory) = executable.parent() else {
        eprintln!("agent-sandbox: the program directory is not known");
        return 125;
    };
    let config = HostConfig::discover(|name| std::env::var(name).ok(), directory);
    ctx.store(SandboxHost::native(config));
    run_host(ctx, env, command)
}

#[cfg(feature = "control")]
#[foundation_core::valtron::valtron(ctx = ctx.clone(), env = env)]
fn run_host(
    ctx: foundation_context::Ctx,
    env: foundation_core::env::Env,
    command: SandboxCommand,
) -> i32 {
    foundation_sandbox::cli::sandbox::run(ctx, SandboxCli { command })
}
