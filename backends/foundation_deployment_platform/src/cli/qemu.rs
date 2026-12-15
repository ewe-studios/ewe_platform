//! QEMU-only CLI commands (snapshot, resize-disk, mount, adopt, refresh-network, export).
//! These require direct QEMU access (monitor socket, qcow2 manipulation).

use std::fmt::Write as _;
use std::path::Path;

use crate::config::{DisplayMode, get_profile};
use clap::ArgMatches;
use foundation_context::Ctx;

type BoxedError = Box<dyn std::error::Error + Send + Sync>;

fn resolve_profile(name: &str) -> std::result::Result<crate::config::VmProfile, BoxedError> {
    get_profile(name)
        .cloned()
        .map_err(|e| Box::new(e) as BoxedError)
}

/// Attach to an already-running VM via its state file + monitor socket.
fn attach_running(
    profile: &crate::config::VmProfile,
    ctx: Ctx,
) -> std::result::Result<crate::qemu::QemuVm, BoxedError> {
    let vm_state = crate::state::load(profile.name).map_err(|e| Box::new(e) as BoxedError)?;
    let pid = vm_state
        .pid
        .ok_or_else(|| format!("VM '{}' is not running", profile.name))?;
    let monitor = std::path::PathBuf::from(&vm_state.monitor_socket);

    let resolved = crate::qemu::ResolvedPorts {
        ssh_port: vm_state.ssh_port,
        winrm_port: vm_state.winrm_port,
        rdp_port: vm_state.rdp_port,
        vnc_port: vm_state.vnc_port,
    };

    let vm = crate::qemu::QemuVm::adopt_running(
        profile.clone(),
        std::path::PathBuf::from(&vm_state.disk_path),
        pid,
        &monitor,
        resolved,
        ctx,
    )?;

    Ok(vm)
}

pub fn cmd_snapshot(args: &ArgMatches, ctx: &Ctx) -> std::result::Result<(), BoxedError> {
    match args.subcommand() {
        Some(("save", m)) => {
            let name = m.get_one::<String>("profile").unwrap();
            let snap_name = m.get_one::<String>("name").unwrap();
            let profile = resolve_profile(name)?;
            let mut vm = attach_running(&profile, ctx.clone())?;
            crate::qemu::snapshot::save(&mut vm, snap_name)?;
            println!("Snapshot '{snap_name}' saved for VM '{name}'");
        }
        Some(("load", m)) => {
            let name = m.get_one::<String>("profile").unwrap();
            let snap_name = m.get_one::<String>("name").unwrap();
            let profile = resolve_profile(name)?;
            let mut vm = attach_running(&profile, ctx.clone())?;
            crate::qemu::snapshot::load(&mut vm, snap_name)?;
            println!("Restored VM '{name}' to snapshot '{snap_name}'");
        }
        Some(("delete", m)) => {
            let name = m.get_one::<String>("profile").unwrap();
            let snap_name = m.get_one::<String>("name").unwrap();
            let profile = resolve_profile(name)?;
            let mut vm = attach_running(&profile, ctx.clone())?;
            crate::qemu::snapshot::delete(&mut vm, snap_name)?;
            println!("Snapshot '{snap_name}' deleted for VM '{name}'");
        }
        Some(("list", m)) => {
            let name = m.get_one::<String>("profile").unwrap();
            let profile = resolve_profile(name)?;
            let mut vm = attach_running(&profile, ctx.clone())?;
            let snapshots = crate::qemu::snapshot::list(&mut vm)?;
            if snapshots.is_empty() {
                println!("No snapshots found for VM '{name}'");
            } else {
                println!("{:<8} {:<20} {:<12} {:<22}", "ID", "TAG", "SIZE", "DATE");
                println!("{}", "-".repeat(65));
                for snap in &snapshots {
                    let size = if snap.vm_clock_size > 1_073_741_824 {
                        format!(
                            "{} GB",
                            crate::cli::format::scaled_bytes(snap.vm_clock_size, 1_073_741_824, 1)
                        )
                    } else {
                        format!(
                            "{} MB",
                            crate::cli::format::scaled_bytes(snap.vm_clock_size, 1_048_576, 0)
                        )
                    };
                    println!(
                        "{:<8} {:<20} {:<12} {:<22}",
                        snap.id, snap.tag, size, snap.date
                    );
                }
            }
        }
        _ => {}
    }
    Ok(())
}

pub fn cmd_resize_disk(args: &ArgMatches) -> std::result::Result<(), BoxedError> {
    let name = args.get_one::<String>("profile").unwrap();
    let plus_gb = *args.get_one::<u32>("plus_gb").unwrap();
    let profile = resolve_profile(name)?;

    let disk_path = profile.image_cache_path();
    crate::qemu::disk::resize(&disk_path, plus_gb)?;

    println!("Resized {} by +{}GB", disk_path.display(), plus_gb);
    Ok(())
}

pub fn cmd_mount(args: &ArgMatches) -> std::result::Result<(), BoxedError> {
    match args.subcommand() {
        Some(("status", m)) => {
            let name = m.get_one::<String>("profile").unwrap();
            let profile = resolve_profile(name)?;

            let disk_path = profile.image_cache_path();
            let vm_state = crate::state::load(name).ok();

            println!("Mount configuration for VM '{}':", profile.name);
            println!("  OS: {:?}", profile.os);
            println!("  Disk: {}", disk_path.display());
            if let Some(ref s) = vm_state {
                println!("  PID: {:?}", s.pid);
                println!("  Running: {}", s.pid.is_some());
            } else {
                println!("  Running: no");
            }

            println!("  Host path (project): . (current directory)");
            println!("  Guest tag: {}", crate::qemu::mount::DEFAULT_TAG);
            println!("  Guest path: {}", crate::qemu::mount::DEFAULT_GUEST_PATH);
            println!("  Protocol: 9p/virtio");
        }
        Some(("verify", m)) => {
            let name = m.get_one::<String>("profile").unwrap();
            let profile = resolve_profile(name)?;

            let mut session = crate::ssh::connect(&profile)?;
            let verify_cmd =
                crate::qemu::mount::verify_mount_command(crate::qemu::mount::DEFAULT_GUEST_PATH);
            let output = crate::ssh::exec(&mut session, &verify_cmd)?;
            if output.contains("OK") {
                println!("Project mount is active in VM '{}'", profile.name);
            } else {
                println!("Project mount is NOT active in VM '{}'", profile.name);
                println!("  Ensure the VM was started with project mount enabled.");
            }
        }
        _ => {}
    }
    Ok(())
}

/// Wait for VM SSH to be ready, with timeout.
/// Returns the SSH session once connected.
fn wait_for_ssh_ready(
    profile: &crate::config::VmProfile,
    timeout_secs: u64,
    ctx: &Ctx,
) -> Result<crate::ssh::VmSession, BoxedError> {
    let deadline = ctx.clock().now() + std::time::Duration::from_secs(timeout_secs);

    while ctx.clock().now() < deadline {
        match crate::ssh::connect(profile) {
            Ok(session) => {
                return Ok(session);
            }
            Err(e) => {
                if e.to_string().contains("authentication") {
                    return Err(format!("SSH auth failed: {e}").into());
                }
                std::thread::sleep(std::time::Duration::from_secs(2));
            }
        }
    }

    Err("Timeout waiting for SSH".into())
}

/// Check whether the requested guest mount is available.
fn verify_mount(
    session: &mut crate::ssh::VmSession,
    mount_type: &str,
    guest_path: &str,
    profile: &crate::config::VmProfile,
) -> (bool, String) {
    let mut diagnosis = String::new();
    let success = match mount_type {
        "virtiofs" => verify_virtiofs_mount(session, guest_path, profile, &mut diagnosis),
        "smb" => verify_smb_mount(session, profile, &mut diagnosis),
        "9p" => verify_9p_mount(session, guest_path, profile, &mut diagnosis),
        "none" => {
            diagnosis.push_str("  No mount configured (--type=none)\n");
            true
        }
        _ => {
            writeln!(diagnosis, "  Unknown mount type: {mount_type}")
                .expect("writing to a string cannot fail");
            false
        }
    };
    (success, diagnosis)
}

fn verify_virtiofs_mount(
    session: &mut crate::ssh::VmSession,
    guest_path: &str,
    profile: &crate::config::VmProfile,
    diagnosis: &mut String,
) -> bool {
    diagnosis.push_str("  Checking virtiofs...\n");
    let check = crate::ssh::exec(
        session,
        "$p1='C:\\Program Files\\Virtio-Win\\VioFS\\virtiofs.exe'; $p2='C:\\Program Files (x86)\\Virtio-Win\\VioFS\\virtiofs.exe'; if (Test-Path $p1) { 'VIRTIOFS_OK' } elseif (Test-Path $p2) { 'VIRTIOFS_OK_X86' } else { 'VIRTIOFS_MISSING' }",
    );
    match check {
        Ok(output) if output.contains("VIRTIOFS_OK") => {
            diagnosis.push_str("  ✓ virtiofs.exe found\n");
        }
        _ => {
            let registry_check = crate::ssh::exec(
                session,
                "$reg=Get-ItemProperty 'HKLM:\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Virtio-win-driver-installer' -ErrorAction SilentlyContinue; if ($reg -and $reg.InstallLocation -and (Test-Path (Join-Path $reg.InstallLocation 'VioFS\\virtiofs.exe'))) { 'VIRTIOFS_OK_REG' } else { 'VIRTIOFS_MISSING' }",
            );
            if matches!(registry_check, Ok(output) if output.contains("VIRTIOFS_OK")) {
                diagnosis.push_str("  ✓ virtiofs.exe found via registry\n");
            } else {
                diagnosis.push_str("  ✗ virtiofs.exe not found\n");
                writeln!(
                    diagnosis,
                    "    Fix: Run 'testbed bootstrap {}'",
                    profile.name
                )
                .expect("writing to a string cannot fail");
            }
        }
    }

    let mount_check = crate::ssh::exec(
        session,
        &format!("if (Test-Path '{guest_path}') {{ 'MOUNT_OK' }} else {{ 'MOUNT_MISSING' }}"),
    );
    match mount_check {
        Ok(output) if output.contains("MOUNT_OK") => {
            let file_check = crate::ssh::exec(
                session,
                &format!("Test-Path (Join-Path '{guest_path}' 'Cargo.toml')"),
            );
            if file_check.is_ok() {
                writeln!(diagnosis, "  ✓ Mount accessible: {guest_path}")
                    .expect("writing to a string cannot fail");
                true
            } else {
                diagnosis.push_str("  ⚠ Mount exists but files not readable\n");
                false
            }
        }
        _ => {
            writeln!(diagnosis, "  ✗ Mount point missing: {guest_path}")
                .expect("writing to a string cannot fail");
            diagnosis.push_str("    The scheduled task may not have run.\n");
            writeln!(diagnosis, "    Check: testbed exec {} --method winrm 'Get-ScheduledTask -TaskName FoundationTestbed*'", profile.name)
                .expect("writing to a string cannot fail");
            false
        }
    }
}

fn verify_smb_mount(
    session: &mut crate::ssh::VmSession,
    profile: &crate::config::VmProfile,
    diagnosis: &mut String,
) -> bool {
    diagnosis.push_str("  Checking SMB...\n");
    let smb_check = crate::ssh::exec(
        session,
        "if (Test-Path 'Z:\\') { 'SMB_OK' } else { 'SMB_MISSING' }",
    );
    match smb_check {
        Ok(output) if output.contains("SMB_OK") => {
            diagnosis.push_str("  ✓ SMB mounted at Z:\\\n");
            true
        }
        _ => {
            diagnosis.push_str("  → SMB not mounted\n");
            diagnosis.push_str(r"    To mount inside VM: net use Z: \\\10.0.2.4\\qemu");
            diagnosis.push('\n');
            diagnosis.push_str("    Or: testbed exec ");
            diagnosis.push_str(profile.name);
            writeln!(
                diagnosis,
                r#" --method winrm "net use Z: \\\10.0.2.4\\qemu""#
            )
            .expect("writing to a string cannot fail");
            false
        }
    }
}

fn verify_9p_mount(
    session: &mut crate::ssh::VmSession,
    guest_path: &str,
    profile: &crate::config::VmProfile,
    diagnosis: &mut String,
) -> bool {
    diagnosis.push_str("  Checking 9p mount...\n");
    let mount_check = crate::ssh::exec(
        session,
        &format!("mount | grep '{guest_path}' || echo 'NOT_MOUNTED'"),
    );
    match mount_check {
        Ok(output) if output.contains("9p") => {
            writeln!(diagnosis, "  ✓ 9p mount active at {guest_path}")
                .expect("writing to a string cannot fail");
            true
        }
        _ => {
            diagnosis.push_str("  → 9p not mounted, attempting auto-mount...\n");
            let mount_cmd = format!(
                "sudo mkdir -p {guest_path} && sudo mount -t 9p -o trans=virtio,version=9p2000.L project {guest_path}"
            );
            match crate::ssh::exec(session, &mount_cmd) {
                Ok(_) => {
                    diagnosis.push_str("  ✓ Auto-mount successful\n");
                    true
                }
                Err(error) => {
                    writeln!(diagnosis, "  ✗ Auto-mount failed: {error}")
                        .expect("writing to a string cannot fail");
                    writeln!(diagnosis, "    Try manual: testbed shell {}", profile.name)
                        .expect("writing to a string cannot fail");
                    false
                }
            }
        }
    }
}

fn run_daemonized_network_test(
    provider: &dyn crate::providers::VmProvider,
    handle: &crate::providers::VmHandle,
    profile: &crate::config::VmProfile,
    mount_type: &str,
    guest_path: &str,
    ctx: &Ctx,
) -> std::result::Result<(), BoxedError> {
    use std::sync::mpsc;
    println!("\n→ Running in daemonize mode - waiting for VM ready in background...");
    let (ready_tx, ready_rx) = mpsc::channel::<Result<crate::ssh::VmSession, String>>();
    let profile_clone = profile.clone();
    let ssh_ctx = ctx.clone();
    std::thread::spawn(
        move || match wait_for_ssh_ready(&profile_clone, 120, &ssh_ctx) {
            Ok(session) => {
                let _ = ready_tx.send(Ok(session));
            }
            Err(error) => {
                let _ = ready_tx.send(Err(error.to_string()));
            }
        },
    );

    let mut session = match ready_rx.recv() {
        Ok(Ok(session)) => {
            println!("✓ SSH connected");
            session
        }
        Ok(Err(error)) => {
            println!("✗ SSH connection failed: {error}");
            println!("\n→ Stopping VM...");
            let _ = provider.stop(handle);
            return Err("VM did not become ready".into());
        }
        Err(_) => {
            println!("✗ Channel error");
            let _ = provider.stop(handle);
            return Err("Failed to receive ready signal".into());
        }
    };

    println!("\n→ Running mount verification...");
    let (success, diagnosis) = verify_mount(&mut session, mount_type, guest_path, profile);
    println!("{diagnosis}");
    if success {
        println!("\n✓ Mount verification PASSED");
    } else {
        println!("\n⚠ Mount verification FAILED - see diagnosis above");
    }
    println!("\n→ Stopping VM...");
    provider.stop(handle)?;
    println!("✓ VM stopped");
    println!("\nNetwork test complete.");
    Ok(())
}

fn prepare_network_mount(
    profile: &crate::config::VmProfile,
    mount_type: &str,
    host_dir: &str,
    guest_dir: Option<String>,
) -> std::result::Result<String, BoxedError> {
    use crate::config::GuestOs;

    // Canonicalize the path
    let canonical_host = std::env::current_dir()?
        .join(host_dir)
        .canonicalize()
        .map_err(|e| format!("Cannot resolve host directory '{host_dir}': {e}"))?;

    println!(
        "Starting VM '{}' with network mount configuration:",
        profile.name
    );
    println!("  Mount type: {mount_type}");
    println!("  Host path: {}", canonical_host.display());

    // Determine guest path
    let effective_guest_path = match guest_dir {
        Some(path) => path,
        None => match profile.os {
            GuestOs::Windows => r"C:\Users\vagrant\project".to_string(),
            _ => "/mnt/project".to_string(),
        },
    };
    println!("  Guest path: {effective_guest_path}");

    // Validate mount type for OS
    match mount_type {
        "virtiofs" => {
            if profile.os != GuestOs::Windows {
                println!("  Note: virtiofs is primarily for Windows. Use '9p' for Linux/macOS.");
            }
        }
        "smb" => {
            if profile.os != GuestOs::Windows {
                return Err("SMB mount is only supported for Windows guests".into());
            }
            println!("  SMB share will be available at: \\10.0.2.4\\qemu");
        }
        "9p" => {
            if profile.os == GuestOs::Windows {
                return Err(
                    "9p mount is not supported for Windows guests. Use virtiofs or SMB".into(),
                );
            }
        }
        "none" => {}
        _ => unreachable!(),
    }

    Ok(effective_guest_path)
}

/// Start a VM with specific network/share configuration for testing.
///
/// Without --daemonize: Start VM, wait for ready, verify mount, keep running
/// With --daemonize: Start VM in background thread, wait for ready, verify mount,
///                   print diagnosis, stop VM
pub fn cmd_network(args: &ArgMatches, ctx: &Ctx) -> std::result::Result<(), BoxedError> {
    use crate::config::DisplayMode;
    use crate::providers::default_provider;
    use crate::state;

    let name = args.get_one::<String>("profile").unwrap();
    let profile = resolve_profile(name)?;

    let mount_type = args
        .get_one::<String>("type")
        .map_or("virtiofs", std::string::String::as_str);
    let host_dir = args
        .get_one::<String>("host-dir")
        .cloned()
        .unwrap_or_else(|| ".".to_string());
    let guest_dir = args.get_one::<String>("guest-dir").cloned();
    let headful = args.get_flag("headful");
    let daemonize = args.get_flag("daemonize");

    let display = if headful {
        DisplayMode::Headful
    } else {
        DisplayMode::Headless
    };

    let effective_guest_path = prepare_network_mount(&profile, mount_type, &host_dir, guest_dir)?;

    // Launch the VM using the default provider
    let provider = default_provider(ctx.clone())?;
    let handle = provider.launch(&profile, display)?;

    // Save state
    let pid = handle.pid().map(i32::cast_unsigned);
    let vm_state = state::VmState {
        profile_name: profile.name.to_string(),
        disk_path: profile.image_cache_path().to_string_lossy().to_string(),
        pid,
        provider_id: handle.provider_id,
        provider_internal_id: handle.internal_id.clone(),
        monitor_socket: String::new(),
        ssh_port: handle.resolved_ports.ssh_port,
        winrm_port: handle.resolved_ports.winrm_port,
        rdp_port: handle.resolved_ports.rdp_port,
        vnc_port: handle.resolved_ports.vnc_port,
        bootstrapped: false,
        created_at: crate::clock::wall_now_rfc3339(ctx),
    };
    state::save(&vm_state)?;

    println!("\n✓ VM '{}' started", profile.name);
    println!("  SSH: 127.0.0.1:{}", handle.resolved_ports.ssh_port);
    if let Some(p) = handle.resolved_ports.winrm_port {
        println!("  WinRM: 127.0.0.1:{p}");
    }
    println!("  VNC: 127.0.0.1:{}", handle.resolved_ports.vnc_port);

    if daemonize {
        return run_daemonized_network_test(
            provider.as_ref(),
            &handle,
            &profile,
            mount_type,
            &effective_guest_path,
            ctx,
        );
    }

    // Non-daemonize: wait for SSH in main thread
    println!("\n→ Waiting for VM to be ready...");
    let mut session = match wait_for_ssh_ready(&profile, 120, ctx) {
        Ok(session) => {
            println!("✓ SSH connected");
            session
        }
        Err(e) => {
            println!("✗ SSH connection failed: {e}");
            println!("\nDiagnosis:");
            println!(
                "  1. Check if VM is running: testbed doctor {}",
                profile.name
            );
            println!("  2. View VM logs: ls ~/.cache/foundation_testbed/logs/");
            return Err("SSH connection failed".into());
        }
    };

    // Run mount verification
    println!("\n→ Running mount verification...");
    let (success, diagnosis) =
        verify_mount(&mut session, mount_type, &effective_guest_path, &profile);
    println!("{diagnosis}");

    if success {
        println!("\n✓ Mount verification PASSED");
    } else {
        println!("\n⚠ Mount verification FAILED");
    }

    println!(
        "\n✓ VM is running. Press Ctrl+C to stop or run 'testbed stop {}'",
        profile.name
    );

    // Keep process alive
    loop {
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
}

pub fn cmd_adopt(args: &ArgMatches, ctx: &Ctx) -> std::result::Result<(), BoxedError> {
    let name = args.get_one::<String>("profile").unwrap();
    let disk = args.get_one::<String>("disk").unwrap();
    let profile = resolve_profile(name)?;

    let (adopted_profile, disk_path) = crate::qemu::adopt(&profile, Path::new(disk), ctx)?;
    println!(
        "Adopted disk {} as VM '{}'",
        disk_path.display(),
        adopted_profile.name
    );
    println!("Start with: testbed start {}", adopted_profile.name);
    Ok(())
}

pub fn cmd_refresh_network(args: &ArgMatches, ctx: &Ctx) -> std::result::Result<(), BoxedError> {
    let name = args.get_one::<String>("profile").unwrap();
    let profile = resolve_profile(name)?;

    let vm = crate::qemu::refresh_network(&profile, DisplayMode::Headless, ctx.clone())?;
    println!("VM '{}' restarted with fresh ports:", profile.name);
    println!("  SSH: 127.0.0.1:{}", vm.resolved_ports.ssh_port);
    if let Some(p) = vm.resolved_ports.winrm_port {
        println!("  WinRM: 127.0.0.1:{p}");
    }
    println!("  VNC: 127.0.0.1:{}", vm.resolved_ports.vnc_port);
    Ok(())
}

pub fn cmd_export(args: &ArgMatches, ctx: &Ctx) -> std::result::Result<(), BoxedError> {
    let name = args.get_one::<String>("profile").unwrap();
    let out = args.get_one::<String>("out").map(std::path::PathBuf::from);
    let store = args.get_one::<String>("store").cloned();
    let version = args
        .get_one::<String>("version")
        .cloned()
        .unwrap_or_else(|| "latest".to_string());
    let notes = args.get_one::<String>("notes").cloned().unwrap_or_default();
    let include_bootstrap = args.get_flag("include-bootstrap");
    let clean = args.get_flag("clean");
    let shrink = args.get_flag("shrink");
    let compression = match args
        .get_one::<String>("compress")
        .map(std::string::String::as_str)
    {
        Some("xz" | "lzma") | None => crate::export::Compression::Xz,
        Some("gzip" | "gz") => crate::export::Compression::Gzip,
        Some("none") => crate::export::Compression::None,
        Some(other) => {
            return Err(
                format!("Unknown compression type: {other}. Use xz, gzip, or none.").into(),
            );
        }
    };

    let opts = crate::export::ExportOptions {
        out,
        store,
        version,
        include_bootstrap,
        clean,
        shrink,
        compression,
        notes,
    };

    crate::export::export_vm(name, &opts, ctx)?;
    Ok(())
}
