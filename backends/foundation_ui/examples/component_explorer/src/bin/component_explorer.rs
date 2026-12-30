//! Unified Component Explorer launcher across desktop, web, Android, and iOS hosts.

use std::{collections::BTreeSet, error::Error, path::PathBuf};

type CliError = Box<dyn Error + Send + Sync>;

#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
enum TargetKind {
    Desktop,
    Web,
    Android,
    Ios,
}

#[derive(Default)]
struct Options {
    targets: BTreeSet<TargetKind>,
    all: bool,
    release: bool,
    address: Option<String>,
    server: Option<String>,
    device: Option<String>,
}

impl Options {
    fn parse() -> Result<Option<Self>, CliError> {
        let mut opts = Self::default();
        let mut args = std::env::args().skip(1);
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "-h" | "--help" => {
                    print_usage();
                    return Ok(None);
                }
                "--desktop" => {
                    opts.targets.insert(TargetKind::Desktop);
                }
                "--web" => {
                    opts.targets.insert(TargetKind::Web);
                }
                "--android" => {
                    opts.targets.insert(TargetKind::Android);
                }
                "--ios" => {
                    opts.targets.insert(TargetKind::Ios);
                }
                "--all" => opts.all = true,
                "--release" => opts.release = true,
                "--address" => {
                    opts.address = Some(args.next().ok_or("Supply an address after --address")?);
                }
                "--server" => {
                    opts.server = Some(args.next().ok_or("Supply a URL after --server")?);
                }
                "--device" => {
                    opts.device = Some(args.next().ok_or("Supply a device ID after --device")?);
                }
                value if value.starts_with('-') => {
                    return Err(format!("Unknown option {value}. Run with --help.").into());
                }
                positional => {
                    if opts.address.is_some() {
                        return Err("Supply at most one loopback address".into());
                    }
                    opts.address = Some(positional.to_owned());
                }
            }
        }
        if !opts.all && opts.targets.is_empty() {
            opts.targets.insert(TargetKind::Web);
        }
        Ok(Some(opts))
    }
}

fn print_usage() {
    println!(
        "Usage: component_explorer [--desktop] [--web] [--android] [--ios] [--all] [OPTIONS]\n\
         \n\
         Platforms:\n\
           --desktop           Launch the native GPUI desktop window\n\
           --web               Start the loopback web dev server (default)\n\
           --android           Build and launch the Android host via foundation_ui_native tasks\n\
           --ios               Build and launch the iOS host via foundation_ui_native tasks\n\
           --all               Start the web server and launch desktop, Android, and iOS\n\
         \n\
         Options:\n\
           --address <ADDR>    Loopback bind address for --web (default: 127.0.0.1:8191)\n\
           --server <URL>      Remote server URL for --desktop\n\
           --device <ID>       Target device or simulator identifier for --android / --ios\n\
           --release           Build mobile targets with the release profile\n\
           -h, --help          Show this help message"
    );
}

#[cfg(any(not(feature = "desktop"), not(feature = "tasks")))]
fn cargo_spawn(args: &[&str]) -> Result<(), CliError> {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
    let status = std::process::Command::new("cargo")
        .arg("run")
        .arg("--locked")
        .arg("--manifest-path")
        .arg(manifest)
        .args(args)
        .status()?;
    if !status.success() {
        return Err(format!("Command failed with status {status}").into());
    }
    Ok(())
}

fn run_web(address: &str) -> Result<(), CliError> {
    #[cfg(feature = "server")]
    {
        component_explorer::server::serve_loopback(address)
    }
    #[cfg(not(feature = "server"))]
    {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
        let status = std::process::Command::new("cargo")
            .args([
                "run",
                "--locked",
                "--features",
                "server",
                "--manifest-path",
            ])
            .arg(manifest)
            .args(["--bin", "component_explorer", "--", "--web", "--address", address])
            .status()?;
        if !status.success() {
            return Err(format!("Web server exited with status {status}").into());
        }
        Ok(())
    }
}

fn run_desktop(server: Option<String>) -> Result<(), CliError> {
    #[cfg(feature = "desktop")]
    {
        component_explorer::desktop_runner::run(server)
    }
    #[cfg(not(feature = "desktop"))]
    {
        let mut args = vec![
            "--no-default-features",
            "--features",
            "desktop",
            "--bin",
            "component_explorer_desktop",
            "--",
        ];
        if let Some(ref endpoint) = server {
            args.push("--server");
            args.push(endpoint);
        }
        cargo_spawn(&args)
    }
}

fn run_mobile(
    target_android: bool,
    target_ios: bool,
    device: Option<&str>,
    release: bool,
) -> Result<(), CliError> {
    #[cfg(feature = "tasks")]
    {
        use foundation_tasks::{TaskContext, TaskEnv};
        use foundation_ui_native::tasks::{project, NativeBuildEnv};
        use foundation_ui_project::application::{Application, Target};

        let explorer_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let app = Application::load(&explorer_dir)?;
        let ctx = foundation_core::env::try_host()?;
        ctx.store(TaskEnv::native(&ctx));
        ctx.store(NativeBuildEnv::from_workspace());
        let task_ctx = TaskContext::new(ctx);

        foundation_core::valtron::block_on_future_scoped(async {
            let mut targets = Vec::new();
            if target_android {
                targets.push(Target::Android);
            }
            if target_ios {
                targets.push(Target::Ios);
            }
            for target in targets {
                let artifact =
                    project::build(&task_ctx, &explorer_dir, &app, target, release, device).await?;
                println!("Built {}: {}", target.directory(), artifact.display());

                let chosen_device = if let Some(id) = device {
                    Some(id.to_owned())
                } else {
                    project::devices::list(&task_ctx, target)
                        .await
                        .ok()
                        .and_then(|list| {
                            list.into_iter()
                                .find(|entry| {
                                    entry.state.eq_ignore_ascii_case("booted")
                                        || entry.state.eq_ignore_ascii_case("device")
                                })
                                .map(|entry| entry.id)
                        })
                };

                if let Some(device_id) = chosen_device {
                    let app_id = app
                        .app_id
                        .as_deref()
                        .ok_or("Missing app_id in ewe-ui.toml")?;
                    let component = app
                        .android
                        .as_ref()
                        .map_or("", |android| android.launch_component.as_str());
                    project::launch(
                        &task_ctx,
                        target,
                        &device_id,
                        app_id,
                        component,
                        &artifact,
                    )
                    .await?;
                    println!("Launched {} on {device_id}", target.directory());
                } else {
                    println!(
                        "No active {} device detected; pass --device <ID> to install and launch {}",
                        target.directory(),
                        artifact.display()
                    );
                }
            }
            Ok::<_, CliError>(())
        })
    }
    #[cfg(not(feature = "tasks"))]
    {
        let mut args = vec!["--features", "tasks", "--bin", "component_explorer", "--"];
        if target_android {
            args.push("--android");
        }
        if target_ios {
            args.push("--ios");
        }
        if release {
            args.push("--release");
        }
        if let Some(id) = device {
            args.push("--device");
            args.push(id);
        }
        cargo_spawn(&args)
    }
}

fn run_all(opts: &Options) -> Result<(), CliError> {
    let address = opts.address.as_deref().unwrap_or("127.0.0.1:8191");
    #[cfg(feature = "server")]
    let server_url = {
        let (listener, bound, app) = component_explorer::server::bind_loopback(address)?;
        let url = format!("http://{bound}");
        println!("READY {url}");
        let signal = std::sync::Arc::new(foundation_ui_http::http::ShutdownSignal::new());
        std::thread::spawn(move || {
            app.server(&bound.to_string())
                .serve_with_listener(&listener, &signal);
        });
        Some(url)
    };
    #[cfg(not(feature = "server"))]
    let server_url = opts
        .server
        .clone()
        .or_else(|| Some(format!("http://{address}")));

    let run_ios = cfg!(target_os = "macos");
    if let Err(error) = run_mobile(true, run_ios, opts.device.as_deref(), opts.release) {
        eprintln!("Mobile platform launch skipped or failed: {error}");
    }
    run_desktop(opts.server.clone().or(server_url))
}

#[cfg_attr(
    any(feature = "server", feature = "desktop", feature = "tasks"),
    foundation_core::valtron::valtron(seed = 0)
)]
fn main() -> Result<(), CliError> {
    let Some(opts) = Options::parse()? else {
        return Ok(());
    };
    if opts.all {
        return run_all(&opts);
    }
    let address = opts.address.as_deref().unwrap_or("127.0.0.1:8191");
    let android = opts.targets.contains(&TargetKind::Android);
    let ios = opts.targets.contains(&TargetKind::Ios);
    if android || ios {
        run_mobile(android, ios, opts.device.as_deref(), opts.release)?;
    }
    if opts.targets.contains(&TargetKind::Desktop) {
        run_desktop(opts.server)?;
    }
    if opts.targets.contains(&TargetKind::Web) {
        run_web(address)?;
    }
    Ok(())
}
