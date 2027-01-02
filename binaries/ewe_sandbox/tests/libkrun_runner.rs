//! The `ewe_sandbox krun` runner tests (feature 09, section 7).
//!
//! These tests run the real runner program. They need no libkrun: the two
//! cases stop before a library call.

#![cfg(all(any(target_os = "linux", target_os = "macos"), feature = "installer"))]

fn runner(args: &[&str]) -> std::process::Output {
    std::process::Command::new(env!("CARGO_BIN_EXE_ewe_sandbox"))
        .arg("krun")
        .args(args)
        .output()
        .expect("the agent_sandbox krun program starts")
}

#[test]
fn config_parse_error_exit_64() {
    let output = runner(&["/nonexistent/krun.json"]);
    assert_eq!(output.status.code(), Some(64));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("agent_sandbox krun:"),
        "the runner explains the bad configuration: {stderr}"
    );
}

#[test]
fn probe_without_library_exit_71() {
    let output = runner(&["--probe", "--libkrun", "/nonexistent/libkrun.dylib"]);
    assert_eq!(output.status.code(), Some(71));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("agent_sandbox krun:"),
        "the runner explains the missing library: {stderr}"
    );
}

/// WHY: A private libkrun package may keep required shared libraries beside libkrun.
/// WHAT: The probe opens those dependencies by path when loader variables are empty.
#[cfg(unix)]
#[test]
fn probe_loads_private_library_dependencies_without_loader_variables() {
    use std::fs;
    use std::process::Command;

    let directory = tempfile::tempdir().expect("make an isolated private runtime");
    let (library, firmware, dependency) = build_private_runtime(directory.path());

    let output = Command::new(env!("CARGO_BIN_EXE_ewe_sandbox"))
        .args(["krun", "--probe", "--libkrun"])
        .arg(&library)
        .args(["--firmware"])
        .arg(&firmware)
        .args(["--dependency"])
        .arg(&dependency)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .output()
        .expect("the clean runner starts");
    assert!(
        output.status.success(),
        "the private runner probes without loader variables: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let probe: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("the runner prints its probe");
    assert_eq!(probe["library"], library.display().to_string());
    assert_eq!(probe["max_vcpus"], 9);

    let config = foundation_sandbox::shared::krun_config::KrunRunnerConfig {
        libkrun_path: Some(library.clone()),
        libkrun_dependencies: vec![dependency],
        firmware_path: Some(firmware),
        kernel: None,
        vcpus: 1,
        memory_mib: 512,
        boot_root: directory.path().join("root"),
        user_root: None,
        slave_path: directory.path().join("missing-slave"),
        slave_socket: directory.path().join("slave.sock"),
        slave_port: 1024,
        tsi_inet: false,
        mounts: Vec::new(),
        disks: Vec::new(),
        log_level: 2,
        slave_log_level: None,
        lifeline_fd: None,
    };
    let config_path = directory.path().join("krun.json");
    fs::write(
        &config_path,
        serde_json::to_vec(&config).expect("encode the runner configuration"),
    )
    .expect("write the runner configuration");
    let launch = Command::new(env!("CARGO_BIN_EXE_ewe_sandbox"))
        .arg("krun")
        .arg(config_path)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("HOME", directory.path())
        .output()
        .expect("the clean runner starts");
    let launch_error = String::from_utf8_lossy(&launch.stderr);
    assert_eq!(launch.status.code(), Some(70), "{launch_error}");
    assert!(
        launch_error.contains("cannot read the slave program"),
        "the runner loaded the private dependency before it read the slave: {launch_error}"
    );
}

fn build_private_runtime(
    directory: &std::path::Path,
) -> (std::path::PathBuf, std::path::PathBuf, std::path::PathBuf) {
    use std::process::Command;

    let (support_source, libkrun_source) = write_private_runtime_sources(directory);
    let dependency = directory.join(if cfg!(target_os = "macos") {
        "libprivate-test-dependency.dylib"
    } else {
        "libprivate-test-dependency.so"
    });
    let library = directory.join(if cfg!(target_os = "macos") {
        "libkrun.1.dylib"
    } else {
        "libkrun.so.1"
    });
    let firmware = directory.join(if cfg!(target_os = "macos") {
        "libkrunfw.5.dylib"
    } else {
        "libkrunfw.so.5"
    });
    let dependency_name = dependency
        .file_stem()
        .and_then(|name| name.to_str())
        .and_then(|name| name.strip_prefix("lib"))
        .expect("the dependency has a linker name");

    let mut dependency_build = Command::new("cc");
    if cfg!(target_os = "macos") {
        dependency_build.args([
            "-dynamiclib",
            "-Wl,-install_name,libprivate-test-dependency.dylib",
        ]);
    } else {
        dependency_build.args([
            "-shared",
            "-fPIC",
            "-Wl,-soname,libprivate-test-dependency.so",
        ]);
    }
    let dependency_output = dependency_build
        .arg("-o")
        .arg(&dependency)
        .arg(&support_source)
        .output()
        .expect("the C compiler starts");
    assert!(
        dependency_output.status.success(),
        "build the private dependency: {}",
        String::from_utf8_lossy(&dependency_output.stderr)
    );

    let mut library_build = Command::new("cc");
    if cfg!(target_os = "macos") {
        library_build.args(["-dynamiclib", "-Wl,-install_name,libkrun.1.dylib"]);
    } else {
        library_build.args(["-shared", "-fPIC", "-Wl,-soname,libkrun.so.1"]);
    }
    let library_output = library_build
        .arg("-o")
        .arg(&library)
        .arg(&libkrun_source)
        .arg("-L")
        .arg(directory)
        .arg(format!("-l{dependency_name}"))
        .output()
        .expect("the C compiler starts");
    assert!(
        library_output.status.success(),
        "build the libkrun fixture: {}",
        String::from_utf8_lossy(&library_output.stderr)
    );

    let mut firmware_build = Command::new("cc");
    if cfg!(target_os = "macos") {
        firmware_build.args(["-dynamiclib", "-Wl,-install_name,libkrunfw.5.dylib"]);
    } else {
        firmware_build.args(["-shared", "-fPIC", "-Wl,-soname,libkrunfw.so.5"]);
    }
    let firmware_output = firmware_build
        .arg("-o")
        .arg(&firmware)
        .arg(&support_source)
        .output()
        .expect("the C compiler starts");
    assert!(
        firmware_output.status.success(),
        "build the firmware fixture: {}",
        String::from_utf8_lossy(&firmware_output.stderr)
    );
    (library, firmware, dependency)
}

fn write_private_runtime_sources(
    directory: &std::path::Path,
) -> (std::path::PathBuf, std::path::PathBuf) {
    use std::fs;

    let support_source = directory.join("support.c");
    let libkrun_source = directory.join("libkrun.c");
    fs::write(&support_source, "int private_value(void) { return 9; }\n")
        .expect("write the dependency source");
    fs::write(
        &libkrun_source,
        r"
extern int private_value(void);
int krun_set_log_level(unsigned int value) { return (int)value; }
int krun_create_ctx(void) { return 1; }
int krun_set_vm_config(unsigned int context, unsigned char cpus, unsigned int memory) { return (int)(context + cpus + memory); }
int krun_add_virtiofs3(unsigned int context, const char *tag, const char *path, unsigned long long shm, _Bool read_only) { return (int)(context + shm + read_only + (tag != 0) + (path != 0)); }
int krun_fs_add_overlay_file(unsigned int context, const char *tag, const char *path, const unsigned char *data, unsigned long length, unsigned int mode, _Bool one_shot) { return (int)(context + length + mode + one_shot + (tag != 0) + (path != 0) + (data != 0)); }
int krun_disable_implicit_vsock(unsigned int context) { return (int)context; }
int krun_add_vsock(unsigned int context, unsigned int flags) { return (int)(context + flags); }
int krun_add_vsock_port2(unsigned int context, unsigned int port, const char *path, _Bool listen) { return (int)(context + port + listen + (path != 0)); }
int krun_set_port_map(unsigned int context, const char *const *ports) { return (int)(context + (ports != 0)); }
int krun_set_exec(unsigned int context, const char *path, const char *const *args, const char *const *env) { return (int)(context + (path != 0) + (args != 0) + (env != 0)); }
int krun_start_enter(unsigned int context) { return (int)context; }
int krun_get_max_vcpus(void) { return private_value(); }
int krun_has_feature(unsigned long long feature) { return (int)feature; }
int krun_set_kernel(unsigned int context, const char *path, unsigned int format, const char *command_line, const char *initramfs) { return (int)(context + format + (path != 0) + (command_line != 0) + (initramfs != 0)); }
",
    )
    .expect("write the libkrun source");
    (support_source, libkrun_source)
}
