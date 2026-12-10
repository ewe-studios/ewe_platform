//! Native Windows access control probe for a private management pipe.

use std::{
    path::Path,
    process::Command,
    time::{Duration, Instant},
};

#[test]
fn windows_named_pipe_is_account_scoped() {
    let disposable_runner = std::env::var_os("GITHUB_ACTIONS").is_some_and(|value| value == "true")
        && std::env::var_os("RUNNER_ENVIRONMENT").is_some_and(|value| value == "github-hosted");
    if !disposable_runner {
        eprintln!("Run the PowerShell probe on a disposable native Windows host.");
        return;
    }
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/windows_local_pipe/probe.ps1");
    let mut child = Command::new("pwsh.exe")
        .args(["-NoLogo", "-NoProfile", "-NonInteractive", "-File"])
        .arg(script)
        .spawn()
        .expect("start the Windows named pipe proof");
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        if let Some(status) = child
            .try_wait()
            .expect("wait for the Windows named pipe proof")
        {
            assert!(status.success(), "Windows named pipe proof: {status}");
            return;
        }
        if Instant::now() >= deadline {
            child.kill().expect("stop the Windows named pipe proof");
            child.wait().expect("reap the Windows named pipe proof");
            panic!("Windows named pipe proof timed out");
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}
