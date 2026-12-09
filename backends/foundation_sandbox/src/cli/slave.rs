//! The `agent_sandbox slave` command (feature 06).
//!
//! The arguments are the command line first and the kernel command line second
//! (feature 01, section 6.3). A microVM gives the slave no arguments and sets
//! `ewe.listen=` in `/proc/cmdline`.

use clap::Parser;

use crate::cli::parse_listen;
use crate::native::slave::{run as run_slave, ListenAddr, SlaveArgs};

/// The `agent_sandbox slave` program.
#[derive(Debug, Parser)]
#[command(
    name = "slave",
    bin_name = "agent_sandbox slave",
    about = "Serve SlaveService in a sandbox"
)]
pub struct SlaveCli {
    /// The slave diagnostic level. The default is DEBUG.
    #[arg(long)]
    pub log_level: Option<tracing::level_filters::LevelFilter>,

    /// The listen address: `vsock:<port>`, `unix:<path>` or `tcp:<host>:<port>`.
    #[arg(long)]
    pub listen: Option<String>,

    /// Advertise this authenticated host slave name.
    #[arg(long, requires = "token_file")]
    pub name: Option<crate::shared::ids::SlaveName>,

    /// A private file whose first line contains the named slave credential.
    #[arg(long, requires = "name")]
    pub token_file: Option<std::path::PathBuf>,

    /// Also serve `SandboxService` on this listener (feature 11).
    ///
    /// The inner control plane runs Firecracker micro virtual machines (VMs)
    /// in this process. A build without the `control` and `firecracker`
    /// features ignores this argument and reports `can_control: false`.
    #[arg(long)]
    pub control: bool,

    /// The directory under which file calls that name a plain root work.
    #[arg(long, default_value = "/")]
    pub plain_root: std::path::PathBuf,

    /// The mode of the Unix domain socket file, in octal.
    ///
    /// Default `600`. A container sets `666`: the slave runs as root there and
    /// the control plane on the host is a normal user. The run directory's own
    /// mode keeps other users out.
    #[arg(long, default_value = "600", value_parser = parse_octal_mode)]
    pub socket_mode: u32,
    /// Start and expose the services declared in this manifest.
    #[cfg(feature = "guest-services")]
    #[arg(long)]
    pub service_manifest: Option<std::path::PathBuf>,
}

/// Parses an octal file mode, such as `666` or `0600`.
fn parse_octal_mode(value: &str) -> Result<u32, String> {
    let text = value.trim_start_matches("0o").trim_start_matches('0');
    let text = if text.is_empty() { "0" } else { text };
    u32::from_str_radix(text, 8).map_err(|error| format!("{value} is not an octal mode: {error}"))
}

/// The Linux kernel runs `/init` directly as process identifier 1.
#[must_use]
pub fn is_kernel_init(program: Option<&str>, process_id: i32) -> bool {
    process_id == 1 && program == Some("/init")
}

/// Run the hidden unpack child before starting any threads.
#[must_use]
pub fn unpack_child(args: &[std::ffi::OsString]) -> Option<i32> {
    use crate::native::slave::unpack::{run_unpack_child, UNPACK_CHILD_FLAG};

    if args.get(1).and_then(|arg| arg.to_str()) != Some(UNPACK_CHILD_FLAG) {
        return None;
    }
    let (Some(dest), Some(options)) = (
        args.get(2).and_then(|arg| arg.to_str()),
        args.get(3).and_then(|arg| arg.to_str()),
    ) else {
        eprintln!("agent_sandbox slave: the unpack child needs a target and options");
        return Some(64);
    };
    Some(run_unpack_child(dest, options))
}

/// Parse and run the standalone Linux guest command.
#[cfg(feature = "slave-cli")]
#[must_use]
pub fn run_standalone() -> i32 {
    use clap::{CommandFactory as _, FromArgMatches as _};

    let args: Vec<_> = std::env::args_os().take(4).collect();
    if is_kernel_init(
        args.first().and_then(|arg| arg.to_str()),
        crate::native::slave::sys::getpid(),
    ) {
        return run_process(SlaveCli::parse_from(["/init"]));
    }
    if let Some(code) = unpack_child(&args) {
        return code;
    }

    let matches = SlaveCli::command()
        .name("agent-sandbox-slave")
        .bin_name("agent-sandbox-slave")
        .get_matches();
    run_process(SlaveCli::from_arg_matches(&matches).unwrap_or_else(|error| error.exit()))
}

/// Block child signals before a thread can start and run the slave.
#[must_use]
pub fn run_process(cli: SlaveCli) -> i32 {
    if let Err(error) = crate::native::slave::block_sigchld() {
        eprintln!("agent_sandbox slave: the signal mask failed: {error}");
        return 70;
    }
    let ctx = foundation_context::Ctx::host();
    match foundation_core::env::system(&ctx) {
        Ok(env) => {
            ctx.store(env);
        }
        Err(error) => {
            eprintln!("agent_sandbox slave: the environment is unavailable: {error}");
            return 70;
        }
    }
    run(ctx, cli)
}

/// Parses the arguments and runs the slave.
///
/// It returns the exit code when the slave is not process identifier 1, and
/// never returns when it is.
#[must_use = "the exit code must reach the caller"]
pub fn run(ctx: foundation_context::Ctx, cli: SlaveCli) -> i32 {
    let (mount_error, cmdline_value) = resolve_listen(
        crate::native::slave::sys::getpid(),
        crate::native::slave::pid1::in_container(),
        || {
            crate::native::slave::pid1::mount_kernel_file_systems(
                &crate::shared::host::SlaveHost::native(),
            )
        },
        listen_from_cmdline,
    );
    let level = cli
        .log_level
        .or_else(|| kernel_arg("ewe.log-level=").and_then(|level| level.parse().ok()))
        .or_else(|| {
            std::env::var(crate::native::SLAVE_LOG_LEVEL_ENV)
                .ok()
                .and_then(|level| level.parse().ok())
        })
        .unwrap_or(tracing::level_filters::LevelFilter::DEBUG);
    initialize_diagnostics(level);
    foundation_logging::debug!(target: "sandbox_slave", stage = "startup", "sandbox slave");
    foundation_logging::trace!(target: "sandbox_slave", stage = "configuration", "resolve listener");
    if let Some(error) = mount_error {
        eprintln!("agent_sandbox slave: the kernel file systems did not mount: {error}");
    }
    let value = if let Some(value) = cli.listen {
        value
    } else if let Some(value) = cmdline_value {
        value
    } else {
        eprintln!("agent_sandbox slave: no listen address");
        return 64;
    };
    let address = match parse_listen(&value) {
        Ok(crate::shared::listen::ListenAddress::Unix { path }) => ListenAddr::Unix { path },
        Ok(crate::shared::listen::ListenAddress::Tcp { addr }) => ListenAddr::Tcp { addr },
        Ok(crate::shared::listen::ListenAddress::Vsock { port }) => ListenAddr::Vsock { port },
        Err(error) => {
            eprintln!("agent_sandbox slave: {error}");
            return 64;
        }
    };
    if let (Some(name), Some(path)) = (cli.name, cli.token_file) {
        match crate::native::slave::SlaveIdentity::from_file(
            &crate::native::host::NativeFs,
            name,
            &path,
            &crate::shared::limits::SandboxLimits::default(),
        ) {
            Ok(identity) => {
                ctx.store(identity);
            }
            Err(error) => {
                eprintln!("agent_sandbox slave: {error}");
                return 64;
            }
        }
    }
    #[cfg(feature = "guest-services")]
    if let Some(path) = cli
        .service_manifest
        .or_else(|| std::env::var_os("EWE_SANDBOX_SERVICE_MANIFEST").map(std::path::PathBuf::from))
    {
        let credential = match std::env::var("EWE_SANDBOX_SERVICE_TOKEN") {
            Ok(token) if !token.is_empty() => crate::shared::Secret::new(token),
            _ => {
                eprintln!("agent_sandbox slave: the guest service credential is missing");
                return 64;
            }
        };
        match load_guest_services(&path, credential) {
            Ok(services) => {
                ctx.store(services);
            }
            Err(error) => {
                eprintln!("agent_sandbox slave: {error}");
                return 64;
            }
        }
    }
    let clock = ctx.clock();
    let started = clock.now();
    foundation_logging::trace!(target: "sandbox_slave", stage = "listen", "start serving");
    let code = run_slave(
        ctx,
        SlaveArgs {
            listen: address,
            control: cli.control || control_from_cmdline(),
            plain_root: cli.plain_root,
            socket_mode: cli.socket_mode,
        },
    );
    foundation_logging::trace!(target: "sandbox_slave", stage = "shutdown", elapsed_ms = %clock.now().duration_since(started).as_millis(), exit_code = code, "slave stopped");
    code
}

#[cfg(feature = "guest-services")]
fn load_guest_services(
    path: &std::path::Path,
    credential: crate::shared::Secret,
) -> crate::shared::error::SandboxResult<crate::native::slave::services::GuestServices> {
    use crate::shared::error::SandboxError;
    use crate::shared::host::HostFs;

    let limits = crate::shared::limits::SandboxLimits::default();
    let fs = crate::native::host::NativeFs;
    let maximum = limits.max_message_bytes;
    if fs.file_size(path)? > maximum as u64 {
        return Err(SandboxError::ArtifactTooLarge {
            limit: maximum as u64,
            message: "the guest service manifest exceeds the configured size".into(),
        }
        .into());
    }
    let bytes = fs.read(path, maximum)?;
    crate::native::slave::services::GuestServices::from_manifest(&bytes, credential, limits)
}

/// Mounts the kernel file systems before the kernel command line is read.
///
/// A micro virtual machine (VM) starts this program as process identifier 1
/// from an initramfs. The kernel mounts no file system there, so
/// `/proc/cmdline` is unreadable until `/proc` is mounted. The kernel command
/// line holds the listen address and the control role (issue #1432).
///
/// The mount runs only for process identifier 1 outside a container. A
/// container runtime mounted the kernel file systems already, and a second
/// mount of `/dev` would hide the container devices.
pub fn resolve_listen(
    process_id: i32,
    in_container: bool,
    mount: impl FnOnce() -> std::io::Result<()>,
    read_cmdline: impl FnOnce() -> Option<String>,
) -> (Option<std::io::Error>, Option<String>) {
    // Mount first. In a micro VM this process is PID 1, and `/proc/cmdline`
    // is unreadable until `/proc` is mounted (issue #1432).
    let error = if process_id == 1 && !in_container {
        mount().err()
    } else {
        None
    };
    (error, read_cmdline())
}

fn initialize_diagnostics(level: tracing::level_filters::LevelFilter) {
    use tracing_subscriber::filter::filter_fn;
    use tracing_subscriber::layer::{Layer as _, SubscriberExt as _};

    let layer = tracing_subscriber::fmt::layer()
        .with_writer(std::io::stderr)
        .with_ansi(false)
        .with_filter(filter_fn(|meta| meta.target() == "sandbox_slave"));
    let subscriber = tracing_subscriber::registry().with(level).with(layer);
    if let Err(error) = tracing::subscriber::set_global_default(subscriber) {
        eprintln!("ewe_sandbox slave: cannot initialize diagnostics: {error}");
    }
}

/// The value of a named argument from the Linux kernel command line.
#[cfg(target_os = "linux")]
fn kernel_arg(prefix: &str) -> Option<String> {
    let text = std::fs::read_to_string("/proc/cmdline").ok()?;
    text.split_ascii_whitespace()
        .find_map(|word| word.strip_prefix(prefix))
        .map(ToString::to_string)
}

#[cfg(not(target_os = "linux"))]
fn kernel_arg(_prefix: &str) -> Option<String> {
    None
}

fn listen_from_cmdline() -> Option<String> {
    kernel_arg("ewe.listen=")
}

/// Whether the kernel command line asks for the control role (`ewe.control=1`).
///
/// A micro virtual machine (VM) gives the slave no arguments, so the key is
/// the only way to ask a guest slave for the control role.
#[cfg(target_os = "linux")]
fn control_from_cmdline() -> bool {
    std::fs::read_to_string("/proc/cmdline").is_ok_and(|text| {
        text.split_ascii_whitespace()
            .any(|word| word == "ewe.control=1")
    })
}

/// Another target has no kernel command line.
#[cfg(not(target_os = "linux"))]
fn control_from_cmdline() -> bool {
    false
}
