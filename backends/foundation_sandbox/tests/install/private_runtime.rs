//! Check the packaged private runtime on a host with libkrun virtualization.
//! See docs/guides/local/how-to-run-local-sandboxes.md for the operator steps.

use std::ffi::OsStr;
use std::fs;
use std::path::Path;
use std::process::{Command, Output};

#[test]
#[ignore = "requires a staged operator release and libkrun virtualization"]
#[allow(
    clippy::too_many_lines,
    reason = "the same installation is verified before and after repair"
)]
fn install_and_repair_a_packaged_runtime() {
    let package = std::env::var_os("EWE_TEST_PRIVATE_KRUN_PACKAGE")
        .expect("set EWE_TEST_PRIVATE_KRUN_PACKAGE to an unpacked verified candidate");
    let fixture = tempfile::tempdir().expect("make a private home");
    let home = fixture.path().join("home");
    let source = fixture.path().join("source");
    fs::create_dir_all(&home).expect("create the private home");
    for directory in ["bin", "lib/ewe-sandbox"] {
        fs::create_dir_all(source.join(directory)).expect("stage package directories");
    }
    let package = Path::new(&package);
    for member in ["SHA256SUMS", "bin/ewe_sandbox"] {
        fs::copy(package.join(member), source.join(member)).expect("stage a package file");
    }
    for entry in fs::read_dir(package.join("lib/ewe-sandbox")).expect("read runtime libraries") {
        let entry = entry.expect("read private library");
        fs::copy(
            entry.path(),
            source.join("lib/ewe-sandbox").join(entry.file_name()),
        )
        .expect("stage a private library");
    }
    let network_helper = "bin/agent_sandbox";
    if package.join(network_helper).is_file() {
        fs::copy(package.join(network_helper), source.join(network_helper))
            .expect("stage the separate Firecracker network helper");
    }
    let operator = source.join("bin/ewe_sandbox");
    let standalone = fixture.path().join("ewe_sandbox");
    fs::copy(&operator, &standalone).expect("copy the operator outside the source package");

    let infra = home.join(".config/ewe_sandbox/infra");
    let pointer = infra.join("libkrun-current");
    let config = home.join("config/ewe_sandbox/independent-setting");
    fs::create_dir_all(config.parent().expect("config parent")).expect("create config root");
    fs::write(&config, b"preserve").expect("write an independent setting");

    success(&operator, &home, &["install"]);
    let first = fs::read_to_string(&pointer).expect("read the active generation");
    success(&operator, &home, &["install"]);
    assert_eq!(
        fs::read_to_string(&pointer).expect("read the active generation"),
        first
    );

    let manifest = source.join("SHA256SUMS");
    let verified = fs::read_to_string(&manifest).expect("read the verified package manifest");
    let invalid = verified
        .lines()
        .map(|line| {
            if line.contains("libkrunfw") {
                format!("{}{}", "0".repeat(64), &line[64..])
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    fs::write(&manifest, invalid).expect("stage an invalid upgrade");
    let rejected = run(&operator, &home, &["install", "--driver", "libkrun"]);
    assert!(!rejected.status.success());
    assert!(
        text(&rejected).contains("checksum mismatch"),
        "{}",
        text(&rejected)
    );
    assert_eq!(
        fs::read_to_string(&pointer).expect("read the active generation"),
        first
    );
    boot(&standalone, &home);
    fs::write(&manifest, verified).expect("restore the original manifest");

    fs::rename(&source, fixture.path().join("moved-source")).expect("move the original package");
    let runtime = infra.join(&first).join("runtime");
    let doctor = success(&standalone, &home, &["doctor", "--driver", "libkrun"]);
    assert!(
        doctor.contains(standalone.to_str().expect("operator path is UTF-8")),
        "{doctor}"
    );
    boot(&standalone, &home);

    let libraries = runtime.join("lib/ewe-sandbox");
    let firmware = fs::read_dir(&libraries)
        .expect("read the active libraries")
        .map(|entry| entry.expect("read an active library").path())
        .find(|path| {
            path.file_name()
                .is_some_and(|name| name.as_encoded_bytes().starts_with(b"libkrunfw"))
        })
        .expect("find private firmware");
    fs::remove_file(&firmware).expect("damage the fixture runtime");
    let missing = run(&standalone, &home, &["doctor", "--driver", "libkrun"]);
    assert!(!missing.status.success());
    assert!(
        text(&missing).contains(&firmware.display().to_string()),
        "{}",
        text(&missing)
    );

    success(&standalone, &home, &["install", "--driver", "libkrun"]);
    let repaired = fs::read_to_string(&pointer).expect("read the repaired generation");
    assert_ne!(repaired, first);
    let repaired_runtime = infra.join(&repaired).join("runtime");
    assert!(repaired_runtime
        .join("lib/ewe-sandbox")
        .join(firmware.file_name().expect("firmware name"))
        .is_file());
    assert_eq!(
        fs::read(&config).expect("read the independent setting"),
        b"preserve"
    );
    success(&standalone, &home, &["doctor", "--driver", "libkrun"]);
    boot(&standalone, &home);

    fs::remove_dir_all(repaired_runtime).expect("remove the isolated runtime directory");
    success(&standalone, &home, &["install", "--driver", "libkrun"]);
    assert_ne!(
        fs::read_to_string(pointer).expect("read the restored generation"),
        repaired
    );
    boot(&standalone, &home);
}

fn boot(operator: &Path, home: &Path) {
    let output = success(
        operator,
        home,
        &[
            "run",
            "--driver",
            "libkrun",
            "--image",
            "ewe/alpine:3.22.8",
            "--",
            "/bin/echo",
            "ready",
        ],
    );
    assert!(output.lines().any(|line| line == "ready"), "{output}");
}

fn run(operator: &Path, home: &Path, args: &[&str]) -> Output {
    Command::new(operator)
        .args(args)
        .env_clear()
        .env(
            "PATH",
            std::env::var_os("PATH")
                .as_deref()
                .unwrap_or(OsStr::new("/usr/bin:/bin")),
        )
        .env("HOME", home)
        .current_dir(home)
        .output()
        .expect("run the sandbox operator")
}

fn success(operator: &Path, home: &Path, args: &[&str]) -> String {
    let output = run(operator, home, args);
    let text = text(&output);
    assert!(
        output.status.success(),
        "{args:?} exited with {}\n{text}",
        output.status
    );
    text
}

fn text(output: &Output) -> String {
    format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}
