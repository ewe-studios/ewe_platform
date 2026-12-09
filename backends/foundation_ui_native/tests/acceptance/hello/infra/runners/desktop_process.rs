//! Launch the desktop application and inspect its real native window.

use std::{
    ffi::OsStr,
    path::Path,
    process::{Child, Command, Stdio},
};

pub(super) struct Application {
    child: Child,
    probe: tempfile::TempDir,
}

fn compile_probe() -> tempfile::TempDir {
    let native = Path::new(env!("CARGO_MANIFEST_DIR"));
    let artefacts = native.join("../../.artefacts/hello");
    std::fs::create_dir_all(&artefacts).expect("Create Hello artifacts directory");
    let build = tempfile::Builder::new()
        .prefix("macos-probe-")
        .tempdir_in(artefacts)
        .expect("Create a build directory for the macOS observation probe");
    let module = build.path().join("EweMacOSObservations.swiftmodule");
    let object = build.path().join("Observations.o");
    let source = native.join("../../desktop/macos/Sources/EweMacOSObservations/Observations.swift");

    run_swift_compiler(
        Command::new("/usr/bin/swiftc")
            .args([
                "-parse-as-library",
                "-emit-module",
                "-emit-object",
                "-module-name",
                "EweMacOSObservations",
                "-emit-module-path",
            ])
            .arg(module)
            .arg("-o")
            .arg(&object)
            .arg(source),
    );
    run_swift_compiler(
        Command::new("/usr/bin/swiftc")
            .arg("-I")
            .arg(build.path())
            .arg(native.join("tests/acceptance/hello/macos_observe.swift"))
            .arg(object)
            .arg("-o")
            .arg(build.path().join("observe")),
    );
    build
}

fn run_swift_compiler(command: &mut Command) {
    let result = command.output().expect("Run the Swift compiler");
    assert!(
        result.status.success(),
        "Compile the macOS observation probe: {}",
        String::from_utf8_lossy(&result.stderr)
    );
}

impl Application {
    pub(super) fn launch<const N: usize>(args: [&OsStr; N]) -> Self {
        let probe = compile_probe();
        let child = Command::new(env!("CARGO_BIN_EXE_foundation-desktop-hello"))
            .args(args)
            .stdin(Stdio::null())
            .spawn()
            .expect("Launch the Foundation desktop process");
        Self { child, probe }
    }

    pub(super) fn observe<T: serde::de::DeserializeOwned>(&self, args: &[&OsStr]) -> T {
        let observation = Command::new(self.probe.path().join("observe"))
            .arg(self.child.id().to_string())
            .args(args)
            .output()
            .expect("Query the desktop window through macOS Accessibility");
        assert!(
            observation.status.success(),
            "macOS accessibility failed: {}",
            String::from_utf8_lossy(&observation.stderr)
        );
        serde_json::from_slice(&observation.stdout).expect("Read native window observation")
    }
}

impl Drop for Application {
    fn drop(&mut self) {
        if matches!(self.child.try_wait(), Ok(None)) {
            if let Err(error) = self.child.kill() {
                tracing::error!(%error, "Stop test desktop window");
            }
        }
        if let Err(error) = self.child.wait() {
            tracing::error!(%error, "Wait for test desktop window");
        }
    }
}
