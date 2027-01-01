//! VM testbed CLI (moved here from `foundation_testbed`, spec-53 Feature 11).
//!
//! Provides clap subcommands for VM lifecycle via the Provider trait,
//! plus provider-specific extras (QEMU snapshots, etc.). Enabled by the
//! `cli` feature, which implies `vms`.
//!
//! Usage:
//! - Standalone `testbed` binary: see `src/bin/testbed.rs`
//!   (`cargo install --path backends/foundation_deployment_platform --features cli --bin testbed`)
//! - Embedded in another CLI: `foundation_deployment_platform::cli::command()`
//!   and `foundation_deployment_platform::cli::run()`

use clap::{ArgMatches, Command};

mod bootstrap;
mod build;
mod debloat;
mod format;
mod provider;
mod qemu;
mod ssh_cmds;
mod winrm_test;

/// Build the complete `testbed` command tree.
///
/// WHY: Returns a ready-made Command so callers can integrate it directly
/// into their own CLI hierarchy. Both the standalone binary and `ewe_platform`
/// use this same definition.
#[must_use]
pub fn command() -> Command {
    Command::new("testbed")
        .about("VM testbed — build, test, and run binaries on virtual machines")
        .subcommand_required(true)
        .subcommands(command_group_1())
        .subcommands(command_group_2())
        .subcommands(command_group_4())
        .subcommands(command_group_3())
        .subcommands(command_group_5())
}

fn command_group_1() -> Vec<Command> {
    vec![
        Command::new("start")
            .about("Boot a VM")
            .arg_required_else_help(true)
            .arg(
                clap::Arg::new("profile")
                    .required(true)
                    .help("VM profile name"),
            )
            .arg(
                clap::Arg::new("headful")
                    .long("headful")
                    .action(clap::ArgAction::SetTrue),
            ),
        Command::new("bootstrap")
            .about("Install development tools on a running VM")
            .arg_required_else_help(true)
            .arg(
                clap::Arg::new("profile")
                    .required(true)
                    .help("VM profile name"),
            )
            .arg(
                clap::Arg::new("force-vsbuild")
                    .long("force-vsbuild-install")
                    .action(clap::ArgAction::SetTrue)
                    .help("Skip VS Build Tools precheck and force reinstallation (Windows only)"),
            ),
        Command::new("build")
            .about("Build a project inside a VM and retrieve artifacts")
            .arg_required_else_help(true)
            .arg(
                clap::Arg::new("profile")
                    .required(true)
                    .help("VM profile name"),
            )
            .arg(
                clap::Arg::new("project")
                    .long("project")
                    .short('p')
                    .required(true)
                    .help("Path to the project directory to build"),
            )
            .arg(
                clap::Arg::new("target")
                    .long("target")
                    .short('t')
                    .help("Target triple override (e.g., x86_64-pc-windows-msvc)"),
            )
            .arg(
                clap::Arg::new("no-artifacts")
                    .long("no-artifacts")
                    .action(clap::ArgAction::SetTrue)
                    .help("Skip artifact retrieval (leave in VM)"),
            ),
        Command::new("debloat")
            .about("Remove pre-installed bloatware from a Windows VM")
            .arg_required_else_help(true)
            .arg(
                clap::Arg::new("profile")
                    .required(true)
                    .help("VM profile name"),
            ),
        Command::new("stop")
            .about("Gracefully shut down a VM")
            .arg_required_else_help(true)
            .arg(
                clap::Arg::new("profile")
                    .required(true)
                    .help("VM profile name"),
            ),
        Command::new("import")
            .about("Download a VM image for the given profile")
            .arg_required_else_help(true)
            .arg(
                clap::Arg::new("profile")
                    .required(true)
                    .help("VM profile name"),
            ),
        Command::new("doctor")
            .about("Health checks for host and/or VM")
            .arg(clap::Arg::new("profile").help("VM profile name")),
        Command::new("ls").about("List all known VMs"),
    ]
}

fn command_group_2() -> Vec<Command> {
    vec![
        Command::new("winrm-test")
            .about("Test WinRM script write and elevated execution (debug tool)")
            .arg_required_else_help(true)
            .arg(
                clap::Arg::new("profile")
                    .required(true)
                    .help("VM profile name"),
            )
            .arg(
                clap::Arg::new("script")
                    .long("script")
                    .help("Path to a local .ps1 file to write and execute"),
            )
            .arg(
                clap::Arg::new("timeout")
                    .long("timeout")
                    .default_value("60")
                    .help("Timeout in seconds"),
            ),
        Command::new("exec")
            .about("Run a command inside a VM")
            .arg_required_else_help(true)
            .arg(
                clap::Arg::new("profile")
                    .required(true)
                    .help("VM profile name"),
            )
            .arg(clap::Arg::new("cmd").required(true).help("Command to run"))
            .arg(
                clap::Arg::new("method")
                    .long("method")
                    .value_parser(["ssh", "winrm"])
                    .default_value("ssh")
                    .help("Connection method (ssh or winrm)"),
            ),
        Command::new("shell")
            .about("Open an interactive SSH shell to a VM")
            .arg_required_else_help(true)
            .arg(
                clap::Arg::new("profile")
                    .required(true)
                    .help("VM profile name"),
            ),
        Command::new("run")
            .about("Launch a compiled binary inside a VM")
            .arg(
                clap::Arg::new("profile")
                    .required(true)
                    .help("VM profile name"),
            )
            .arg(clap::Arg::new("bin").long("bin").help("Binary name to run")),
    ]
}

fn command_group_4() -> Vec<Command> {
    vec![
        Command::new("screenshot")
            .about("Capture a screenshot of a VM display")
            .arg_required_else_help(true)
            .arg(
                clap::Arg::new("profile")
                    .required(true)
                    .help("VM profile name"),
            )
            .arg(
                clap::Arg::new("out")
                    .long("out")
                    .required(true)
                    .help("Output path"),
            ),
        Command::new("logs")
            .about("View build or run logs from a VM")
            .arg(
                clap::Arg::new("profile")
                    .required(true)
                    .help("VM profile name"),
            )
            .arg(
                clap::Arg::new("follow")
                    .long("follow")
                    .action(clap::ArgAction::SetTrue),
            )
            .arg(
                clap::Arg::new("errors")
                    .long("errors")
                    .action(clap::ArgAction::SetTrue),
            )
            .arg(
                clap::Arg::new("tail")
                    .long("tail")
                    .action(clap::ArgAction::Set)
                    .value_parser(clap::value_parser!(u32)),
            )
            .arg(clap::Arg::new("kind").long("kind").default_value("build")),
        Command::new("push")
            .about("Push a file or directory to a VM")
            .arg_required_else_help(true)
            .arg(
                clap::Arg::new("profile")
                    .required(true)
                    .help("VM profile name"),
            )
            .arg(
                clap::Arg::new("from")
                    .long("from")
                    .required(true)
                    .help("Local path"),
            )
            .arg(
                clap::Arg::new("to")
                    .long("to")
                    .required(true)
                    .help("Guest path"),
            ),
        Command::new("pull")
            .about("Pull a file from a VM")
            .arg_required_else_help(true)
            .arg(
                clap::Arg::new("profile")
                    .required(true)
                    .help("VM profile name"),
            )
            .arg(
                clap::Arg::new("from")
                    .long("from")
                    .required(true)
                    .help("Guest path"),
            )
            .arg(
                clap::Arg::new("to")
                    .long("to")
                    .required(true)
                    .help("Local path"),
            ),
    ]
}

fn command_group_3() -> Vec<Command> {
    vec![
        Command::new("init")
            .about("Scaffold project with testbed.toml, scripts, and .gitignore")
            .arg(
                clap::Arg::new("vms")
                    .long("vm")
                    .short('m')
                    .action(clap::ArgAction::Append)
                    .help("VM profile name (default: windows-build, linux-build, macos-build)"),
            ),
        Command::new("snapshot")
            .about("VM snapshot operations (QEMU only)")
            .subcommand_required(true)
            .subcommand(
                Command::new("save")
                    .about("Save a VM state snapshot")
                    .arg(clap::Arg::new("profile").required(true))
                    .arg(clap::Arg::new("name").required(true)),
            )
            .subcommand(
                Command::new("load")
                    .about("Restore a VM state snapshot")
                    .arg(clap::Arg::new("profile").required(true))
                    .arg(clap::Arg::new("name").required(true)),
            )
            .subcommand(
                Command::new("delete")
                    .about("Delete a VM state snapshot")
                    .arg(clap::Arg::new("profile").required(true))
                    .arg(clap::Arg::new("name").required(true)),
            )
            .subcommand(
                Command::new("list")
                    .about("List VM snapshots")
                    .arg(clap::Arg::new("profile").required(true)),
            ),
        Command::new("resize-disk")
            .about("Grow a VM disk image (QEMU only)")
            .arg_required_else_help(true)
            .arg(
                clap::Arg::new("profile")
                    .required(true)
                    .help("VM profile name"),
            )
            .arg(
                clap::Arg::new("plus_gb")
                    .long("plus-gb")
                    .required(true)
                    .help("GB to add")
                    .value_parser(clap::value_parser!(u32)),
            ),
        Command::new("mount")
            .about("Project mount diagnostics (QEMU only)")
            .subcommand_required(true)
            .subcommand(
                Command::new("status")
                    .about("Show current mount configuration")
                    .arg(clap::Arg::new("profile").required(true)),
            )
            .subcommand(
                Command::new("verify")
                    .about("Verify the project mount is active inside a VM")
                    .arg(clap::Arg::new("profile").required(true)),
            ),
    ]
}

fn command_group_5() -> Vec<Command> {
    vec![
        Command::new("network")
                        .about("Start a VM with specific network/share configuration for testing (QEMU only)")
                        .arg_required_else_help(true)
                        .arg(clap::Arg::new("profile").required(true).help("VM profile name (e.g., windows-build)"))
                        .arg(
                            clap::Arg::new("type")
                                .long("type")
                                .value_parser(["virtiofs", "smb", "9p", "none"])
                                .default_value("virtiofs")
                                .help("Mount type to use for project sharing"),
                        )
                        .arg(
                            clap::Arg::new("host-dir")
                                .long("host-dir")
                                .help("Host directory to share (default: current directory)")
                                .default_value("."),
                        )
                        .arg(
                            clap::Arg::new("guest-dir")
                                .long("guest-dir")
                                .help("Guest mount point (default: /mnt/project for Linux, C:\\Users\\vagrant\\project for Windows)")
                        )
                        .arg(
                            clap::Arg::new("headful")
                                .long("headful")
                                .action(clap::ArgAction::SetTrue)
                                .help("Run with graphical display (VNC viewer auto-launches)"),
                        )
                        .arg(
                            clap::Arg::new("daemonize")
                                .long("daemonize")
                                .action(clap::ArgAction::SetTrue)
                                .help("Run QEMU in background after boot completes"),
                        )
                        .arg(
                            clap::Arg::new("test-only")
                                .long("test-only")
                                .action(clap::ArgAction::SetTrue)
                                .help("Exit after verifying mount (for automated testing)"),
                        ),
        Command::new("adopt")
                        .about("Register an existing qcow2 image as a managed VM (QEMU only)")
                        .arg_required_else_help(true)
                        .arg(clap::Arg::new("profile").required(true).help("VM profile name"))
                        .arg(clap::Arg::new("disk").long("disk").required(true).help("Path to qcow2 disk")),
        Command::new("refresh-network")
                        .about("Reallocate ports and relaunch a VM with fresh port forwarding (QEMU only)")
                        .arg_required_else_help(true)
                        .arg(clap::Arg::new("profile").required(true).help("VM profile name")),
        Command::new("export")
                        .about("Export a VM as a pre-built qcow2 image (QEMU only)")
                        .arg_required_else_help(true)
                        .arg(clap::Arg::new("profile").required(true).help("VM profile name"))
                        .arg(clap::Arg::new("out").long("out").help("Output path"))
                        .arg(clap::Arg::new("store").long("store").help("Store path"))
                        .arg(clap::Arg::new("version").long("version").help("Version string"))
                        .arg(clap::Arg::new("notes").long("notes").help("Release notes"))
                        .arg(clap::Arg::new("include-bootstrap").long("include-bootstrap").action(clap::ArgAction::SetTrue))
                        .arg(clap::Arg::new("clean").long("clean").action(clap::ArgAction::SetTrue))
                        .arg(clap::Arg::new("shrink").long("shrink").action(clap::ArgAction::SetTrue))
                        .arg(clap::Arg::new("compress").long("compress").default_value("none").help("Post-factum compression: none (default), gzip, xz")),
    ]
}

/// Dispatch to the appropriate command handler.
///
/// The command dispatch is the host entry point: it builds the one real clock
/// and passes it down. Every handler that starts a VM, waits on one, or records
/// a timestamp reads that clock, never the process clock (AGENTS rule 11).
/// Run a parsed `testbed` command.
///
/// # Errors
///
/// Returns an error when the command handler fails.
pub fn run(args: &ArgMatches) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let ctx = foundation_core::env::try_host()?;
    match args.subcommand() {
        // Provider-agnostic commands
        Some(("start", m)) => provider::cmd_start(m, &ctx),
        Some(("stop", m)) => provider::cmd_stop(m, &ctx),
        Some(("import", m)) => provider::cmd_import(m, &ctx),
        Some(("doctor", m)) => provider::cmd_doctor(m, &ctx),
        Some(("ls", _)) => provider::cmd_ls(),
        Some(("winrm-test", m)) => winrm_test::cmd_winrm_test(m, &ctx),
        Some(("bootstrap", m)) => bootstrap::cmd_bootstrap(m, &ctx),
        Some(("build", m)) => build::cmd_build(m, &ctx),
        Some(("debloat", m)) => debloat::cmd_debloat(m, &ctx),
        // SSH-based commands
        Some(("exec", m)) => ssh_cmds::cmd_exec(m, &ctx),
        Some(("shell", m)) => ssh_cmds::cmd_shell(m),
        Some(("run", m)) => ssh_cmds::cmd_run(m, &ctx),
        Some(("screenshot", m)) => ssh_cmds::cmd_screenshot(m, &ctx),
        Some(("logs", m)) => ssh_cmds::cmd_logs(m),
        Some(("push", m)) => ssh_cmds::cmd_push(m),
        Some(("pull", m)) => ssh_cmds::cmd_pull(m),
        // Init
        Some(("init", m)) => provider::cmd_init(m),
        // QEMU-specific
        Some(("snapshot", sub)) => qemu::cmd_snapshot(sub, &ctx),
        Some(("resize-disk", m)) => qemu::cmd_resize_disk(m),
        Some(("mount", m)) => qemu::cmd_mount(m),
        Some(("network", m)) => qemu::cmd_network(m, &ctx),
        Some(("adopt", m)) => qemu::cmd_adopt(m, &ctx),
        Some(("refresh-network", m)) => qemu::cmd_refresh_network(m, &ctx),
        Some(("export", m)) => qemu::cmd_export(m, &ctx),
        _ => {
            eprintln!("unknown testbed subcommand");
            Ok(())
        }
    }
}

/// Run the `ewe_testbed` command-line process.
pub fn run_main() {
    let _pool = foundation_core::valtron::initialize_pool(42, None);
    let matches = command().get_matches();
    if let Err(err) = run(&matches) {
        eprintln!("error: {err}");
        std::process::exit(1);
    }
}
