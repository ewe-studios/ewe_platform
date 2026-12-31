//! # Browser process supervision (spec-43 phase-1 §4)
//!
//! A test owns a browser process and a private profile. The default profile lasts one launch.
//! A test fixture can retain a profile across a restart.
//!
//! Chromium selects a remote debugging port when it starts. The process guard reads the endpoint from
//! `DevToolsActivePort`. The guard reaps the browser when it drops. The last profile handle removes
//! the test directory.

use std::io::{self, Read};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{
    atomic::{AtomicBool, AtomicU64, Ordering},
    Arc,
};
use std::time::Duration;

use foundation_compact::time::unix_millis;
use foundation_context::Ctx;

use crate::cdp::launch::{resolve_browser, Browser, LaunchConfig};
use crate::error::{BrowserError, Result};
use crate::pause::{pause, WaitConfig};

/// A fresh, reusable profile for one test fixture.
#[derive(Clone, Debug)]
pub struct TestBrowserProfile(Arc<ProfileDirectory>);

#[derive(Debug)]
struct ProfileDirectory {
    path: PathBuf,
    in_use: AtomicBool,
}

impl TestBrowserProfile {
    /// Create a fresh profile under the fixture directory.
    ///
    /// The last handle removes the profile after the browser exits.
    ///
    /// # Errors
    /// The fixture directory does not permit creating a profile.
    pub fn create(parent: impl AsRef<Path>, ctx: &Ctx) -> Result<Self> {
        let path = parent.as_ref().join(profile_name(ctx));
        std::fs::create_dir(&path)?;
        Ok(Self(Arc::new(ProfileDirectory {
            path,
            in_use: AtomicBool::new(false),
        })))
    }

    /// Return the directory that this fixture owns.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.0.path
    }

    fn acquire(&self) -> Result<ProfileLease> {
        if self.0.in_use.swap(true, Ordering::AcqRel) {
            return Err(BrowserError::Launch("The test profile is in use".into()));
        }
        Ok(ProfileLease(self.clone()))
    }
}

impl Drop for ProfileDirectory {
    fn drop(&mut self) {
        if let Err(error) = std::fs::remove_dir_all(&self.path) {
            tracing::warn!(%error, path = %self.path.display(), "Could not remove the browser test profile");
        }
    }
}

struct ProfileLease(TestBrowserProfile);

impl ProfileLease {
    fn path(&self) -> &Path {
        self.0.path()
    }
}

impl Drop for ProfileLease {
    fn drop(&mut self) {
        let TestBrowserProfile(profile) = &self.0;
        profile.in_use.store(false, Ordering::Release);
    }
}

/// A launched browser process and its protocol endpoint.
pub struct BrowserProcess {
    child: Child,
    #[cfg(unix)]
    watcher: Option<Child>,
    _profile: ProfileLease,
    ws_url: String,
}

impl BrowserProcess {
    /// Launch the browser and discover its `webSocketDebuggerUrl` (CDP) or `BiDi`
    /// session endpoint.
    ///
    /// # Errors
    /// [`BrowserError::BrowserNotInstalled`] if the binary is missing,
    /// [`BrowserError::Launch`] on spawn/discovery failure.
    pub fn launch(config: &LaunchConfig, ctx: &Ctx) -> Result<Self> {
        let binary = resolve_browser(config)?;
        let profile = match &config.test_profile {
            Some(profile) => profile.acquire()?,
            None => TestBrowserProfile::create(std::env::temp_dir(), ctx)?.acquire()?,
        };
        match config.browser {
            Browser::Chromium => Self::launch_chromium(&binary, config, profile, ctx),
            Browser::Firefox => Self::launch_firefox(&binary, config, profile, ctx),
        }
    }

    /// Chromium: `--remote-debugging-port=0` + temp profile; discover the CDP WS
    /// from the `DevToolsActivePort` file Chromium writes when ready.
    fn launch_chromium(
        binary: &Path,
        config: &LaunchConfig,
        profile: ProfileLease,
        ctx: &Ctx,
    ) -> Result<Self> {
        let profile_dir = profile.path();
        match std::fs::remove_file(profile_dir.join("DevToolsActivePort")) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
        }
        let mut args = config.base_args();
        args.push(format!("--user-data-dir={}", profile_dir.display()));
        args.push("--remote-debugging-port=0".to_string());
        args.push("about:blank".to_string());

        tracing::debug!(?binary, ?args, "launching chromium");
        let child = spawn(binary, &args, None)?;
        #[cfg(unix)]
        let watcher = spawn_parent_death_watcher(child.id(), profile_dir);

        let ws_url = match discover_ws_url(profile_dir, Duration::from_secs(20), &config.wait, ctx)
        {
            Ok(url) => url,
            Err(e) => {
                #[cfg(unix)]
                if let Some(mut w) = watcher {
                    let _ = w.kill();
                    let _ = w.wait();
                }
                return Err(reap(child, e));
            }
        };
        Ok(Self {
            child,
            #[cfg(unix)]
            watcher,
            _profile: profile,
            ws_url,
        })
    }

    /// Firefox: pick a free port for the Remote Agent, launch with `BiDi` enabled,
    /// and target the BiDi-direct endpoint `ws://127.0.0.1:<port>/session`. (The
    /// engine connect retries while Firefox starts listening.) Chromium-shaped
    /// `extra_args` are not applied to Firefox.
    fn launch_firefox(
        binary: &Path,
        config: &LaunchConfig,
        profile: ProfileLease,
        ctx: &Ctx,
    ) -> Result<Self> {
        let profile_dir = profile.path();
        let port = free_port()?;
        let mut args = vec!["-no-remote".to_string(), "-profile".to_string()];
        args.push(profile_dir.display().to_string());
        if config.headless {
            args.push("-headless".to_string());
        }
        args.push("--remote-debugging-port".to_string());
        args.push(port.to_string());
        args.push("about:blank".to_string());

        tracing::debug!(?binary, ?args, "launching firefox");
        // Firefox requires its home to belong to the launch user. Use the
        // private profile on Linux, including in a hosted container.
        let home = cfg!(target_os = "linux").then_some(profile_dir);
        let child = spawn(binary, &args, home)?;
        // The Remote Agent takes a beat to bind the port. Wait until it accepts a
        // TCP connection BEFORE handing back the URL — the engine's connect is
        // lazy and would otherwise fail permanently against a not-yet-listening
        // port (Chromium avoids this: it writes DevToolsActivePort only once ready).
        if let Err(e) = wait_for_port(port, Duration::from_secs(20), &config.wait, ctx) {
            return Err(reap(child, e));
        }
        // Firefox's BiDi-direct endpoint is `/session` (the root path returns 200
        // and is not a BiDi socket). `session.new` opens a session over it.
        let ws_url = format!("ws://127.0.0.1:{port}/session");
        Ok(Self {
            child,
            #[cfg(unix)]
            watcher: None,
            _profile: profile,
            ws_url,
        })
    }

    pub(crate) fn wait_for_exit(
        &mut self,
        timeout: Duration,
        wait: &WaitConfig,
        ctx: &Ctx,
    ) -> Result<()> {
        let start = ctx.clock().now();
        loop {
            if let Some(status) = self.child.try_wait()? {
                return if status.success() {
                    Ok(())
                } else {
                    Err(BrowserError::Launch(format!(
                        "Browser exited with {status}"
                    )))
                };
            }
            if ctx.clock().now().saturating_duration_since(start) >= timeout {
                return Err(BrowserError::Timeout {
                    op: "close browser".into(),
                    after_ms: u64::try_from(timeout.as_millis()).unwrap_or(u64::MAX),
                });
            }
            pause(ctx, wait.poll_interval, wait);
        }
    }

    /// The browser-level CDP WebSocket URL to connect the engine to.
    #[must_use]
    pub fn ws_url(&self) -> &str {
        &self.ws_url
    }
}

impl Drop for BrowserProcess {
    fn drop(&mut self) {
        if !matches!(self.child.try_wait(), Ok(Some(_))) {
            #[cfg(unix)]
            kill_process_group(self.child.id());
            if let Err(error) = self.child.kill() {
                tracing::debug!(%error, "Browser process stopped before kill");
            }
            if let Err(error) = self.child.wait() {
                tracing::warn!(%error, "Could not reap the browser process");
            }
        }
        #[cfg(unix)]
        if let Some(mut watcher) = self.watcher.take() {
            let _ = watcher.kill();
            let _ = watcher.wait();
        }
    }
}

/// Spawn the browser with stdio silenced and isolated in its own process group on Unix.
fn spawn(binary: &Path, args: &[String], home: Option<&Path>) -> Result<Child> {
    let mut command = Command::new(binary);
    if let Some(home) = home {
        command.env("HOME", home);
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt as _;
        command.process_group(0);
    }
    command
        .args(args)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| BrowserError::Launch(format!("spawn {}: {e}", binary.display())))
}

/// Kill the entire Unix process group (`-pgid`) so renderer and GPU children never leak.
#[cfg(unix)]
fn kill_process_group(child_pid: u32) {
    extern "C" {
        fn kill(pid: i32, sig: i32) -> std::ffi::c_int;
    }
    if let Ok(pgid) = i32::try_from(child_pid) {
        if pgid > 0 {
            // SAFETY: Passing negative `pgid` sends SIGKILL (9) to the child's own process group
            // created with `process_group(0)`.
            unsafe {
                let _ = kill(-pgid, 9);
            }
        }
    }
}

/// Spawn a lightweight out-of-group Unix watcher that terminates the browser process group
/// and removes its temporary profile directory if the parent test binary dies unexpectedly.
#[cfg(unix)]
fn spawn_parent_death_watcher(child_pid: u32, profile_dir: &Path) -> Option<Child> {
    use std::os::unix::process::CommandExt as _;

    let parent_pid = std::process::id();
    let script = "parent=$1; child=$2; dir=$3; \
        while kill -0 \"$child\" 2>/dev/null; do \
            if ! kill -0 \"$parent\" 2>/dev/null; then \
                kill -9 -\"$child\" 2>/dev/null || kill -9 \"$child\" 2>/dev/null; \
                rm -rf \"$dir\"; \
                exit 0; \
            fi; \
            sleep 0.5; \
        done";
    let mut cmd = Command::new("/bin/sh");
    cmd.process_group(0)
        .arg("-c")
        .arg(script)
        .arg("ewe-browser-watcher")
        .arg(parent_pid.to_string())
        .arg(child_pid.to_string())
        .arg(profile_dir.as_os_str())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    cmd.spawn().ok()
}

/// Stop the process after a failed launch and return the original error.
fn reap(mut child: Child, error: BrowserError) -> BrowserError {
    if let Err(stop_error) = child.kill() {
        tracing::debug!(%stop_error, "Browser process stopped before reaping");
    }
    if let Err(wait_error) = child.wait() {
        tracing::warn!(%wait_error, "Could not reap the browser process");
    }
    error
}

/// Poll until `127.0.0.1:port` accepts a TCP connection (the browser's remote
/// agent is listening), or the deadline elapses.
///
/// The deadline and the pause between attempts both follow the `ctx` clock.
///
/// # Errors
/// [`BrowserError::Launch`] when the deadline passes first.
#[doc(hidden)]
pub fn wait_for_port(port: u16, deadline: Duration, wait: &WaitConfig, ctx: &Ctx) -> Result<()> {
    let end = ctx.clock().now() + deadline;
    let addr = format!("127.0.0.1:{port}");
    loop {
        if std::net::TcpStream::connect(&addr).is_ok() {
            return Ok(());
        }
        if ctx.clock().now() >= end {
            return Err(BrowserError::Launch(format!(
                "browser did not open its remote-debugging port {port} within {}s",
                deadline.as_secs()
            )));
        }
        pause(ctx, wait.poll_interval, wait);
    }
}

/// Pick a currently-free TCP port (bind :0, read the port, drop the listener).
/// Small TOCTOU window before the browser binds it — fine for local tests.
fn free_port() -> Result<u16> {
    let listener = TcpListener::bind("127.0.0.1:0")
        .map_err(|e| BrowserError::Launch(format!("pick free port: {e}")))?;
    let port = listener
        .local_addr()
        .map_err(|e| BrowserError::Launch(format!("read free port: {e}")))?
        .port();
    Ok(port)
}

/// A counter that keeps two names from the same millisecond different.
static PROFILE_COUNTER: AtomicU64 = AtomicU64::new(0);

/// A unique temporary profile directory under the system temp dir.
///
/// The wall-clock part comes from `ctx`, through
/// [`foundation_compact::time::unix_millis`]. The sequence part makes a name
/// unique even when two calls read the same millisecond.
#[doc(hidden)]
#[must_use]
pub fn unique_profile_dir(ctx: &Ctx) -> PathBuf {
    std::env::temp_dir().join(profile_name(ctx))
}

fn profile_name(ctx: &Ctx) -> String {
    let millis = unix_millis(ctx.clock().wall_now());
    let sequence = PROFILE_COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("primal-browser-{}-{millis}-{sequence}", std::process::id())
}

/// Poll the `DevToolsActivePort` file Chromium writes into the profile dir;
/// build `ws://127.0.0.1:<port><path>` from its two lines.
///
/// The deadline and the pause between reads both follow the `ctx` clock.
///
/// # Errors
/// [`BrowserError::Launch`] when the deadline passes first.
#[doc(hidden)]
pub fn discover_ws_url(
    profile_dir: &std::path::Path,
    deadline: Duration,
    wait: &WaitConfig,
    ctx: &Ctx,
) -> Result<String> {
    let port_file = profile_dir.join("DevToolsActivePort");
    let end = ctx.clock().now() + deadline;
    loop {
        if let Ok(mut f) = std::fs::File::open(&port_file) {
            let mut contents = String::new();
            if f.read_to_string(&mut contents).is_ok() {
                let mut lines = contents.lines();
                if let (Some(port), Some(path)) = (lines.next(), lines.next()) {
                    if !port.trim().is_empty() && path.starts_with('/') {
                        return Ok(format!("ws://127.0.0.1:{}{}", port.trim(), path.trim()));
                    }
                }
            }
        }
        if ctx.clock().now() >= end {
            return Err(BrowserError::Launch(format!(
                "browser did not expose a CDP endpoint within {}s (no DevToolsActivePort)",
                deadline.as_secs()
            )));
        }
        pause(ctx, wait.poll_interval, wait);
    }
}
