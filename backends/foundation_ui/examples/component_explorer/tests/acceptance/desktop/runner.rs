//! Run and verify one process for each native delivery mode.

use std::{
    env,
    io::{self, BufRead, BufReader, Write as _},
    net::SocketAddr,
    process::{Child, Command, ExitStatus, Stdio},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

use foundation_core::valtron::block_on_future_scoped;

use super::{
    overlap::{send_probe, server_receipt, ReplyOrder, FIXTURE_RECEIPT, PROBE_REQUEST},
    TestResult,
};

pub(super) const STORIES_SCROLL_RECEIPT: &str =
    "Stories wheel reached the final Messages case. Back returned to Stories.";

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
    let mut failures = Vec::new();
    for mode in ["local", "server", "stories-scroll"] {
        if let Err(error) = run_child(mode, timeout, None) {
            failures.push(format!("{mode}: {error}"));
        }
    }
    for language in ["fr", "ar"] {
        for order in [ReplyOrder::LanguageFirst, ReplyOrder::FilesFirst] {
            if let Err(error) = run_child("server", timeout, Some((order, language))) {
                failures.push(format!("{language} {}: {error}", order.setting()));
            }
        }
    }
    if failures.is_empty() {
        println!("Verified both desktop language receipts, the Stories scroll receipt, and four Server overlap receipts");
        Ok(())
    } else {
        Err(format!("Desktop acceptance failures: {}", failures.join("; ")).into())
    }
}

pub(super) fn test_timeout() -> Result<Duration, Box<dyn std::error::Error + Send + Sync>> {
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

fn run_child(mode: &str, timeout: Duration, overlap: Option<(ReplyOrder, &str)>) -> TestResult {
    let fixture = overlap.map(|_| Fixture::start(timeout)).transpose()?;
    let mut command = Command::new(env::current_exe()?);
    command
        .env("EWE_EXPLORER_DESKTOP_MODE", mode)
        .env_remove("EWE_EXPLORER_DESKTOP_PUSH_FAILURE")
        .env_remove("EWE_EXPLORER_DESKTOP_SERVER_ORDER")
        .env_remove("EWE_EXPLORER_DESKTOP_SERVER_LANGUAGE")
        .env_remove("EWE_EXPLORER_DESKTOP_SERVER_ENDPOINT")
        .env_remove("EWE_EXPLORER_DESKTOP_PROBE_PIPE")
        .stdout(Stdio::piped());
    if cfg!(target_os = "macos") {
        command.env("EWE_EXPLORER_MAC_PANEL", "1");
    }

    let expected = if let Some((order, language)) = overlap {
        command
            .env("EWE_EXPLORER_DESKTOP_SERVER_ORDER", order.setting())
            .env("EWE_EXPLORER_DESKTOP_SERVER_LANGUAGE", language);
        println!(
            "Start the Server desktop overlap for {language}, {}",
            order.setting()
        );
        server_receipt(order, language)
    } else if mode == "stories-scroll" {
        println!("Start the Local Stories scroll case");
        STORIES_SCROLL_RECEIPT.to_owned()
    } else {
        println!("Start the {mode} desktop language cases");
        receipt(mode)
    };
    if let Some(fixture) = &fixture {
        command
            .env("EWE_EXPLORER_DESKTOP_SERVER_ENDPOINT", &fixture.endpoint)
            .env("EWE_EXPLORER_DESKTOP_PROBE_PIPE", "1")
            .stdin(Stdio::piped());
    }
    let mut child = OwnedChild(command.spawn()?);
    let started = Instant::now();
    let case_result = verify_child(
        &mut child.0,
        started,
        timeout,
        expected,
        fixture.as_ref().map(|server| server.endpoint.clone()),
    );
    drop(child);
    let fixture_result = fixture.map_or(Ok(()), |fixture| fixture.finish(timeout));
    match (case_result, fixture_result) {
        (Err(case), Err(fixture)) => {
            Err(format!("{case}. Fixture shutdown also failed: {fixture}").into())
        }
        (Err(error), _) | (_, Err(error)) => Err(error),
        (Ok(()), Ok(())) => Ok(()),
    }
}

struct OwnedChild(Child);

impl Drop for OwnedChild {
    fn drop(&mut self) {
        if matches!(self.0.try_wait(), Ok(Some(_))) {
            return;
        }
        if let Err(error) = self.0.kill().and_then(|()| self.0.wait()) {
            eprintln!(
                "Could not stop the desktop test child {}: {error}",
                self.0.id()
            );
        }
    }
}

struct Fixture {
    child: OwnedChild,
    endpoint: String,
}

impl Fixture {
    fn start(timeout: Duration) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let mut child = OwnedChild(
            Command::new(env::current_exe()?)
                .env("EWE_EXPLORER_DESKTOP_MODE", "server-fixture")
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()?,
        );
        let stdout = child
            .0
            .stdout
            .take()
            .ok_or("The fixture has no output pipe")?;
        let (send, receive) = mpsc::sync_channel(1);
        thread::Builder::new()
            .name("desktop-server-fixture".into())
            .spawn(move || {
                let mut send = Some(send);
                for line in BufReader::new(stdout).lines() {
                    let Ok(line) = line else { break };
                    println!("{line}");
                    if let Some((endpoint, send)) = line
                        .strip_prefix(FIXTURE_RECEIPT)
                        .and_then(|endpoint| send.take().map(|send| (endpoint, send)))
                    {
                        let _ = send.send(endpoint.to_owned());
                    }
                }
            })?;
        let endpoint = receive
            .recv_timeout(timeout)
            .map_err(|error| format!("No ready receipt from the desktop fixture: {error}"))?;
        check_fixture_endpoint(&endpoint)?;
        Ok(Self { child, endpoint })
    }

    fn finish(mut self, timeout: Duration) -> TestResult {
        drop(self.child.0.stdin.take());
        let status = wait_for_child(&mut self.child.0, Instant::now(), timeout)?;
        if !status.success() {
            return Err(format!("The desktop fixture exited with {status}").into());
        }
        Ok(())
    }
}

pub(super) fn check_fixture_endpoint(endpoint: &str) -> TestResult {
    let address: SocketAddr = endpoint
        .strip_prefix("http://")
        .ok_or("Expected a loopback HTTP fixture")?
        .parse()?;
    if !address.ip().is_loopback() || address.port() == 0 {
        return Err("The desktop fixture must use an assigned loopback port".into());
    }
    Ok(())
}

fn verify_child(
    child: &mut Child,
    started: Instant,
    timeout: Duration,
    expected: String,
    endpoint: Option<String>,
) -> TestResult {
    let mut input = child.stdin.take();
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
                    if let Some(path) = line.strip_prefix(PROBE_REQUEST) {
                        let endpoint = endpoint
                            .as_deref()
                            .ok_or_else(|| io::Error::other("No desktop fixture"))?;
                        let input = input
                            .as_mut()
                            .ok_or_else(|| io::Error::other("Missing child input pipe"))?;
                        let reply = block_on_future_scoped(send_probe(endpoint, path))
                            .map_err(|error| io::Error::other(error.to_string()))?;
                        writeln!(input, "{reply}")?;
                        input.flush()?;
                    }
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
