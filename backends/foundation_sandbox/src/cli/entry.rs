//! Select a process role before starting its runtime.

#[cfg(feature = "control")]
use crate::cli::sandbox::{SandboxCli, SandboxCommand};
#[cfg(all(feature = "slave", target_os = "linux"))]
use crate::cli::slave::{run_process, unpack_child, SlaveCli};
use clap::{CommandFactory, FromArgMatches, Parser, Subcommand};

#[cfg(all(feature = "firecracker", target_os = "linux"))]
use crate::native::firecracker::linked::{LinkedRuntime, MonitorEntry};

#[derive(Clone, Default)]
struct Runtime {
    #[cfg(feature = "deploy-cloudflare-cli")]
    personal_selection: Option<crate::host_client::PersonalHostSelection>,
    #[cfg(all(feature = "native-lan", feature = "deploy-cloudflare-cli"))]
    local_transport: Option<crate::native::local_tls::LocalTransport>,
    #[cfg(all(feature = "firecracker", target_os = "linux"))]
    monitor: Option<MonitorEntry>,
}

#[derive(Parser)]
#[command(
    name = "agent_sandbox",
    about = "Create sandboxes and run commands",
    version
)]
struct Cli {
    /// Select this personal Worker's owner when multiple registrations share a name.
    #[cfg(feature = "deploy-cloudflare-cli")]
    #[arg(long, global = true)]
    host_owner: Option<String>,
    /// Select this signed-in user when several profiles can use the same Worker.
    #[cfg(feature = "deploy-cloudflare-cli")]
    #[arg(long, global = true)]
    host_user: Option<String>,
    /// Select one management transport from the local discovery record.
    #[cfg(all(feature = "native-lan", feature = "deploy-cloudflare-cli"))]
    #[arg(long, global = true, value_enum)]
    local_transport: Option<crate::native::local_tls::LocalTransport>,
    #[command(subcommand)]
    command: Role,
}

#[derive(Subcommand)]
enum Role {
    #[cfg(feature = "control")]
    #[command(flatten)]
    Host(Box<SandboxCommand>),
    /// Report a changing public address.
    #[cfg(feature = "address-reporter-service")]
    AddressReporter(crate::cli::address_reporter::ReporterArgs),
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
    FcNet(crate::native::firecracker_network::HelperCli),
    #[cfg(all(feature = "firecracker", target_os = "linux"))]
    #[command(name = "fc_publish", hide = true)]
    FcPublish {
        descriptor: i32,
        startup_millis: u64,
    },
    #[cfg(all(feature = "firecracker", target_os = "linux"))]
    #[command(name = "fc_monitor", hide = true)]
    FcMonitor,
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
    /// Use this verified absolute firmware path for the probe.
    #[arg(long, requires = "probe")]
    firmware: Option<std::path::PathBuf>,
    /// Open one verified private library before libkrun. Repeat in dependency order.
    #[arg(long, requires = "probe")]
    dependency: Vec<std::path::PathBuf>,
}

/// Render help output for the given command-line arguments without starting a runtime.
///
/// Returns `Ok(Some(text))` when the arguments request help, `Ok(None)` when they
/// parse as a runnable command, or `Err(error)` on any other parse error.
///
/// # Errors
/// Returns the `clap::Error` when `args` fails to parse for a reason other than help.
pub fn render_help_from<I, T>(args: I) -> Result<Option<String>, clap::Error>
where
    I: IntoIterator<Item = T>,
    T: Into<std::ffi::OsString>,
{
    let args: Vec<std::ffi::OsString> = args.into_iter().map(Into::into).collect();
    match Cli::command().try_get_matches_from(args.iter()) {
        Ok(_) => Ok(None),
        Err(error) if error.kind() == clap::error::ErrorKind::DisplayHelp => {
            #[cfg(feature = "baremetal")]
            if let Some(help) = render_baremetal_help(args.get(1..).unwrap_or_default()) {
                return Ok(Some(help));
            }
            Ok(Some(error.render().to_string()))
        }
        Err(error) => Err(error),
    }
}

/// Select the command before starting its runtime. Return its process exit code.
#[must_use]
pub fn run() -> i32 {
    run_with(Runtime::default())
}

/// Run the Linux operator with the directly linked Firecracker monitor.
#[cfg(all(feature = "firecracker", target_os = "linux"))]
#[must_use]
pub fn run_linked(monitor: MonitorEntry) -> i32 {
    use crate::native::firecracker::jailer;
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.as_slice() == [jailer::SUPERVISOR_ROLE] {
        return jailer::run_supervisor();
    }
    if let Some(code) = crate::native::firecracker::linked::run_jailed(monitor, &args) {
        return code;
    }
    run_with(Runtime {
        monitor: Some(monitor),
        #[cfg(feature = "deploy-cloudflare-cli")]
        personal_selection: None,
        #[cfg(all(feature = "native-lan", feature = "deploy-cloudflare-cli"))]
        local_transport: None,
    })
}

// Some feature profiles never read the runtime; the profiles that read it
// move it into the context. Clippy asks for a reference in the others.
#[allow(clippy::needless_pass_by_value)]
fn run_with(runtime: Runtime) -> i32 {
    #[cfg(not(feature = "control"))]
    let _ = runtime;
    #[cfg(all(feature = "slave", target_os = "linux"))]
    {
        let args: Vec<_> = std::env::args_os().take(4).collect();
        if crate::cli::slave::is_kernel_init(
            args.first().and_then(|arg| arg.to_str()),
            crate::native::slave::sys::getpid(),
        ) {
            // Linux can pass extra kernel arguments to its first process.
            // That process always serves the guest.
            return run_process(SlaveCli::parse_from(["/init"]));
        }
        if let Some(code) = unpack_child(&args) {
            return code;
        }
    }

    let matches = match Cli::command().try_get_matches() {
        Ok(matches) => matches,
        Err(error) => {
            #[cfg(feature = "baremetal")]
            if error.kind() == clap::error::ErrorKind::DisplayHelp
                && try_print_baremetal_help()
            {
                return 0;
            }
            error.exit();
        }
    };
    #[cfg(feature = "deploy-cloudflare-cli")]
    let runtime = {
        let owner = matches.get_one::<String>("host_owner").cloned();
        let signed_in = matches.get_one::<String>("host_user").cloned();
        let mut runtime = runtime;
        runtime.personal_selection = (owner.is_some() || signed_in.is_some())
            .then_some(crate::host_client::PersonalHostSelection { owner, signed_in });
        runtime
    };
    #[cfg(feature = "installer")]
    if let Some(args) = matches.subcommand_matches("install") {
        return host_command(HostCommand::Install(args.clone()), runtime);
    }
    #[cfg(feature = "deploy-cloudflare-cli")]
    if let Some(args) = matches.subcommand_matches("deploy") {
        return host_command(HostCommand::Deploy(args.clone()), runtime);
    }
    #[cfg(feature = "baremetal")]
    if let Some(args) = matches.subcommand_matches("baremetal") {
        return host_command(HostCommand::Baremetal(args.clone()), runtime);
    }
    let cli = Cli::from_arg_matches(&matches).unwrap_or_else(|error| error.exit());
    #[cfg(all(feature = "native-lan", feature = "deploy-cloudflare-cli"))]
    let runtime = Runtime {
        local_transport: cli.local_transport,
        ..runtime
    };
    match cli.command {
        #[cfg(feature = "address-reporter-service")]
        Role::AddressReporter(args) => {
            i32::from(crate::cli::address_reporter::run(args) != std::process::ExitCode::SUCCESS)
        }
        #[cfg(feature = "control")]
        Role::Host(command) => host_command(HostCommand::Sandbox(command), runtime),
        #[cfg(all(feature = "slave", target_os = "linux"))]
        Role::Slave(args) => run_process(args),
        #[cfg(all(
            feature = "libkrun-runner",
            any(target_os = "linux", target_os = "macos")
        ))]
        Role::Krun(args) => run_krun(
            args.config,
            args.libkrun.as_deref(),
            args.firmware.as_deref(),
            &args.dependency,
        ),
        #[cfg(all(feature = "firecracker", target_os = "linux"))]
        Role::FcNet(args) => crate::native::firecracker_network::run_cli(args),
        #[cfg(all(feature = "firecracker", target_os = "linux"))]
        Role::FcPublish {
            descriptor,
            startup_millis,
        } => crate::native::firecracker::published::run(descriptor, startup_millis),
        #[cfg(all(feature = "firecracker", target_os = "linux"))]
        Role::FcMonitor => crate::native::firecracker::linked::run(runtime.monitor),
    }
}

#[cfg(all(
    feature = "libkrun-runner",
    any(target_os = "linux", target_os = "macos")
))]
fn run_krun(
    config: Option<std::path::PathBuf>,
    library: Option<&std::path::Path>,
    firmware: Option<&std::path::Path>,
    dependencies: &[std::path::PathBuf],
) -> i32 {
    use crate::native::{host::native_host_file_system, libkrun::runner};

    let Some(config) = config else {
        return runner::probe_library_with_dependencies(library, firmware, dependencies);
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
) -> Result<crate::native::libkrun::runner::PreparedGuest, (i32, String)> {
    let files = ctx
        .get::<foundation_nativeapis::native::vfs::NativeFs>()
        .ok_or_else(|| (70, "the host file system is unavailable".into()))?;
    crate::native::libkrun::runner::prepare(&files, &config).await
}

#[cfg(feature = "control")]
struct NativeSandboxCommands;

#[cfg(feature = "control")]
#[async_trait::async_trait]
impl crate::cli::sandbox::LocalSandboxCommands for NativeSandboxCommands {
    async fn provider(
        &self,
        ctx: &foundation_context::Ctx,
    ) -> crate::shared::error::SandboxResult<
        std::sync::Arc<dyn crate::shared::control::SandboxProvider>,
    > {
        let manager = crate::native::host::local_manager(ctx, None).await?;
        Ok(manager)
    }

    #[cfg(all(unix, feature = "images"))]
    fn docker(
        &self,
    ) -> crate::shared::error::SandboxResult<
        std::sync::Arc<dyn crate::native::docker::api::DockerApi>,
    > {
        let client = foundation_deployment_docker::DockerClient::connect_with_defaults()
            .map_err(crate::native::docker::api::map_error)?;
        Ok(std::sync::Arc::new(client))
    }
}

#[cfg(feature = "control")]
enum HostCommand {
    Sandbox(Box<SandboxCommand>),
    #[cfg(feature = "installer")]
    Install(clap::ArgMatches),
    #[cfg(feature = "deploy-cloudflare-cli")]
    Deploy(clap::ArgMatches),
    #[cfg(feature = "baremetal")]
    Baremetal(clap::ArgMatches),
}

#[cfg(feature = "control")]
// The runtime is moved into the context in profiles that read its fields.
// Clippy sees the profiles that never read it and asks for a reference.
#[allow(
    clippy::needless_pass_by_value,
    clippy::too_many_lines,
    reason = "the entry point builds host effects and dispatches every enabled command"
)]
fn host_command(command: HostCommand, runtime: Runtime) -> i32 {
    use crate::shared::host::{HostConfig, SandboxHost};
    use foundation_context::Ctx;

    #[cfg(not(all(feature = "firecracker", target_os = "linux")))]
    let _ = runtime;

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
    let native_fs = match crate::native::host::native_host_file_system() {
        Ok(fs) => fs,
        Err(error) => {
            eprintln!("agent_sandbox: {error}");
            return 125;
        }
    };
    let fs = foundation_nativeapis::shared::vfs::dynfs::DynFs::from_async(native_fs.clone());
    ctx.store(native_fs);
    let config = HostConfig::discover(&fs, |name| std::env::var(name).ok(), directory);
    #[cfg(all(
        feature = "libkrun-runner",
        any(target_os = "linux", target_os = "macos")
    ))]
    let config = {
        let mut config = config;
        config.krun_runner_path = Some(executable.clone());
        ctx.store(crate::native::operator::package::RuntimeLocation::discover(
            &executable,
            |name| std::env::var(name).ok(),
        ));
        config
    };
    #[cfg(all(feature = "firecracker", target_os = "linux"))]
    let config = if let Some(entry) = runtime.monitor {
        let mut config = config;
        if std::env::var_os("EWE_FIRECRACKER").is_none() {
            config.firecracker_net_path = Some(executable.clone());
            ctx.store(LinkedRuntime {
                program: executable,
                version: entry.version,
                jailer: crate::native::firecracker::jailer::Policy::discover(|name| {
                    std::env::var_os(name)
                })
                .map_err(|error| error.to_string()),
                allow_unjailed: std::env::var_os("EWE_SANDBOX_ALLOW_UNJAILED")
                    .is_some_and(|option| option == "1"),
            });
        }
        config
    } else {
        config
    };
    #[cfg(all(feature = "native-lan", feature = "deploy-cloudflare-cli"))]
    if let Some(transport) = runtime.local_transport {
        ctx.store(transport);
    }
    #[cfg(feature = "deploy-cloudflare-cli")]
    if let Some(selection) = runtime.personal_selection {
        ctx.store(selection);
    }
    #[cfg(all(feature = "installer", any(target_os = "linux", target_os = "macos")))]
    ctx.store(
        foundation_netio::HttpClientBuilder::new()
            .connect_timeout(config.artifact_limits.connect_timeout)
            .build(),
    );
    #[cfg(all(
        feature = "installer",
        feature = "testing",
        any(target_os = "linux", target_os = "macos")
    ))]
    match crate::native::install::runtime_release::ReleaseEndpoints::testing_from_env() {
        Ok(Some(release)) => ctx.store(release),
        Ok(None) => {}
        Err(error) => {
            eprintln!("ewe_sandbox: {error}");
            return 125;
        }
    }
    ctx.store(SandboxHost::native(config));
    ctx.store(crate::cli::sandbox::LocalSandboxCommandEnv(
        std::sync::Arc::new(NativeSandboxCommands),
    ));
    ctx.store(fs.clone());
    #[cfg(feature = "native-lan")]
    ctx.store(crate::native::local_tls::LocalTlsRoot::discover(|name| {
        std::env::var(name).ok()
    }));
    #[cfg(feature = "deploy-cloudflare-cli")]
    ctx.store(crate::cli::hosts::HostRegistryRoot::discover(&fs, |name| {
        std::env::var(name).ok()
    }));
    #[cfg(feature = "deploy-cloudflare-cli")]
    if std::env::args_os().next().is_some_and(|invocation| {
        std::path::Path::new(&invocation).file_stem() == Some(std::ffi::OsStr::new("ewe_sandbox"))
    }) {
        ctx.store(crate::cli::sandbox::NamedRoutes);
    }
    #[cfg(feature = "installer")]
    if matches!(&command, HostCommand::Install(_)) {
        ctx.store(foundation_tasks::TaskEnv::native(&ctx));
    }
    #[cfg(feature = "deploy-cloudflare-cli")]
    if matches!(&command, HostCommand::Deploy(_))
        || matches!(&command, HostCommand::Sandbox(command) if matches!(command.as_ref(), SandboxCommand::Tasks(_)))
    {
        ctx.store(foundation_tasks::TaskEnv::native(&ctx));
    }
    #[cfg(feature = "baremetal")]
    if matches!(&command, HostCommand::Baremetal(_)) {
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
    #[cfg(all(
        feature = "libkrun-runner",
        any(target_os = "linux", target_os = "macos")
    ))]
    {
        use crate::native::operator::package;
        #[cfg(feature = "installer")]
        let installing = matches!(&command, HostCommand::Install(_));
        #[cfg(not(feature = "installer"))]
        let installing = false;
        #[cfg(feature = "baremetal")]
        let baremetal = matches!(&command, HostCommand::Baremetal(_));
        #[cfg(not(feature = "baremetal"))]
        let baremetal = false;
        let migrating = matches!(
            &command,
            HostCommand::Sandbox(command)
                if matches!(command.as_ref(), SandboxCommand::MigrateNativeStorage(_))
        );
        if !installing && !migrating && !baremetal {
            if let Err(error) = package::use_private_runtime(&ctx).await {
                eprintln!("ewe_sandbox: {error}");
                return 125;
            }
        }
    }
    match command {
        HostCommand::Sandbox(command) => {
            crate::cli::sandbox::run(ctx, SandboxCli { command: *command }).await
        }
        #[cfg(feature = "installer")]
        HostCommand::Install(args) => run_install(ctx, args).await,
        #[cfg(feature = "deploy-cloudflare-cli")]
        HostCommand::Deploy(args) => {
            if args.subcommand().is_none() {
                match crate::cli::deploy::workload_storage(&ctx).await {
                    Ok(filesystem) => ctx.store(filesystem),
                    Err(error) => {
                        eprintln!("ewe_sandbox: {error}");
                        return 125;
                    }
                }
            }
            run_task(ctx, &["deploy"], crate::cli::deploy::task_set, args).await
        }
        #[cfg(feature = "baremetal")]
        HostCommand::Baremetal(args) => run_baremetal(ctx, args).await,
    }
}

#[cfg(feature = "installer")]
async fn run_install(ctx: foundation_context::Ctx, args: clap::ArgMatches) -> i32 {
    run_task(ctx, &["install"], crate::cli::install::task_set, args).await
}

#[cfg(feature = "baremetal")]
fn render_baremetal_help(args: &[std::ffi::OsString]) -> Option<String> {
    let pos = args
        .iter()
        .position(|arg| arg.to_str() == Some("baremetal"))?;
    let subcommand = args[pos + 1..]
        .iter()
        .filter_map(|arg| arg.to_str())
        .find(|arg| !arg.starts_with('-'));
    let mut command = crate::cli::baremetal::BaremetalCli::command();
    let target = match subcommand {
        Some(name) => match command.find_subcommand_mut(name) {
            Some(sub) => sub,
            None => &mut command,
        },
        None => &mut command,
    };
    let mut rendered = target.render_help().to_string();
    rendered.push('\n');
    Some(rendered)
}

#[cfg(feature = "baremetal")]
fn try_print_baremetal_help() -> bool {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let Some(help) = render_baremetal_help(&args) else {
        return false;
    };
    print!("{help}");
    true
}

#[cfg(feature = "baremetal")]
async fn run_baremetal(ctx: foundation_context::Ctx, args: clap::ArgMatches) -> i32 {
    if let Err(error) = crate::cli::baremetal::install_ssh_service(&ctx) {
        eprintln!("ewe_sandbox baremetal: {error}");
        return 125;
    }
    let Some((subcommand, sub_args)) = args.subcommand() else {
        eprintln!("ewe_sandbox baremetal: missing subcommand");
        return 64;
    };
    let Some(segment) = crate::cli::baremetal::subcommand_segment(subcommand) else {
        eprintln!("ewe_sandbox baremetal: unknown subcommand {subcommand}");
        return 64;
    };
    run_task(
        ctx,
        &["baremetal", segment],
        crate::cli::baremetal::task_set,
        sub_args.clone(),
    )
    .await
}

#[cfg(any(
    feature = "installer",
    feature = "deploy-cloudflare-cli",
    feature = "baremetal"
))]
async fn run_task(
    ctx: foundation_context::Ctx,
    path: &[&'static str],
    register: fn() -> Result<foundation_tasks::TaskSet, foundation_tasks::TaskError>,
    args: clap::ArgMatches,
) -> i32 {
    use foundation_tasks::TaskRunner;

    let result = async {
        let mut runner =
            TaskRunner::new(ctx, vec![]).with_name("agent_sandbox", "Manage sandboxes");
        runner.register(register()?)?;
        runner.run_direct_matches(path, args).await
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
