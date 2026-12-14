//! Run and verify one process for each native delivery mode.

use std::{
    env,
    io::{self, BufRead, BufReader},
    process::{Child, Command, ExitStatus, Stdio},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

use super::TestResult;

pub(super) fn dedicated_runner() -> bool {
    env::var("GITHUB_ACTIONS").as_deref() == Ok("true")
        && env::var("RUNNER_ENVIRONMENT").as_deref() == Ok("github-hosted")
}

pub(super) fn run() -> TestResult {
    if cfg!(target_os = "macos") && !dedicated_runner() {
        return Err("Run each macOS mode separately under the external foreground guard".into());
    }
    if cfg!(target_os = "linux")
        && env::var_os("DISPLAY").is_none()
        && env::var_os("WAYLAND_DISPLAY").is_none()
    {
        return Err("Start an isolated X11 or Wayland display first".into());
    }

    let timeout = test_timeout()?;
    let local = run_child("local", timeout);
    let server = run_child("server", timeout);
    match (local, server) {
        (Ok(()), Ok(())) => {
            println!("Verified both desktop language receipts");
            Ok(())
        }
        (local, server) => {
            Err(format!("Desktop language results. Local: {local:?}. Server: {server:?}").into())
        }
    }
}

fn test_timeout() -> Result<Duration, Box<dyn std::error::Error + Send + Sync>> {
    let seconds = match env::var("EWE_EXPLORER_DESKTOP_TIMEOUT_SECONDS") {
        Ok(value) => value.parse::<u64>()?,
        Err(env::VarError::NotPresent) => 90,
        Err(error) => return Err(error.into()),
    };
    if seconds == 0 {
        return Err("Set EWE_EXPLORER_DESKTOP_TIMEOUT_SECONDS to a positive number".into());
    }
    Ok(Duration::from_secs(seconds))
}

pub(super) fn receipt(mode: &str) -> String {
    format!("Desktop language cases passed in {mode} mode")
}

fn run_child(mode: &str, timeout: Duration) -> TestResult {
    let expected = receipt(mode);
    let mut command = Command::new(env::current_exe()?);
    command
        .env("EWE_EXPLORER_DESKTOP_MODE", mode)
        .stdout(Stdio::piped());
    if cfg!(target_os = "macos") {
        command.env("EWE_EXPLORER_MAC_PANEL", "1");
    }

    println!("Start the {mode} desktop language cases");
    let started = Instant::now();
    let mut child = command.spawn()?;
    let result = verify_child(&mut child, started, timeout, expected);
    if result.is_err() && child.try_wait()?.is_none() {
        child.kill()?;
        child.wait()?;
    }
    result
}

fn verify_child(
    child: &mut Child,
    started: Instant,
    timeout: Duration,
    expected: String,
) -> TestResult {
    let stdout = child.stdout.take().ok_or("The child has no output pipe")?;
    let (send, receive) = mpsc::sync_channel(1);
    thread::Builder::new()
        .name("desktop-test-receipt".into())
        .spawn(move || {
            let result = BufReader::new(stdout)
                .lines()
                .try_fold(false, |seen, line| {
                    let line = line?;
                    println!("{line}");
                    Ok::<_, io::Error>(seen || line == expected)
                });
            let _ = send.send(result);
        })?;

    let status = wait_for_child(child, started, timeout)?;
    if !status.success() {
        return Err(format!("The desktop test child exited with {status}").into());
    }
    let time_left = timeout.saturating_sub(started.elapsed());
    if !receive.recv_timeout(time_left)?? {
        return Err("The desktop test child exited without its success receipt".into());
    }
    Ok(())
}

fn wait_for_child(
    child: &mut Child,
    started: Instant,
    timeout: Duration,
) -> io::Result<ExitStatus> {
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(status);
        }
        let time_left = timeout.saturating_sub(started.elapsed());
        if time_left.is_zero() {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                format!("Desktop test child {} exceeded {timeout:?}", child.id()),
            ));
        }
        thread::sleep(time_left.min(Duration::from_millis(25)));
    }
}
