//! Read device settings and supervise platform tool queries.
#[doc(hidden)]
pub mod android;
pub mod ios;
use super::{output::query, NativeBuildEnv};
use foundation_tasks::{
    Cancellation, OutputStream, ProcessCommand, TaskContext, TaskEnv, TaskError, TaskOutput,
    TaskResult,
};
use futures_util::future::{select, BoxFuture, Either};
use std::{collections::BTreeMap, ffi::OsString, time::Duration};
use std::{
    future::Future,
    io,
    path::Path,
    sync::{Arc, Mutex},
};

#[derive(Clone, Default)]
pub struct Options {
    vars: BTreeMap<&'static str, OsString>,
}
impl Options {
    pub(super) fn from_host() -> Self {
        let vars = [
            "ANDROID_HOME",
            "EWE_ANDROID_AUDIO",
            "EWE_ANDROID_MUTE",
            "EWE_ANDROID_SERIAL",
            "EWE_ANDROID_BOOT_TIMEOUT",
            "EWE_ANDROID_VIEW_TIMEOUT",
            "EWE_ANDROID_VIEW_POLL_MS",
            "EWE_AXE_BIN",
            "EWE_TODO_BIN",
            "EWE_TODO_SEED_BIN",
            "EWE_THEME_CAPTURES",
            "EWE_IOS_DEVICE",
            "EWE_SIMCTL_BIN",
        ]
        .into_iter()
        .filter_map(|name| {
            std::env::var_os(name)
                .filter(|s| !s.is_empty())
                .map(|v| (name, v))
        })
        .collect();
        Self { vars }
    }
    pub fn extend_from_host(&mut self, keys: &[&'static str]) {
        self.vars.extend(
            keys.iter()
                .filter_map(|&key| std::env::var_os(key).map(|value| (key, value))),
        );
    }

    /// Set an option in the supplied device environment.
    #[must_use]
    pub fn with_value(mut self, key: &'static str, value: impl Into<OsString>) -> Self {
        self.vars.insert(key, value.into());
        self
    }

    #[must_use]
    pub fn get(&self, key: &str) -> Option<&std::ffi::OsStr> {
        self.vars.get(key).map(OsString::as_os_str)
    }
}

/// Return whether a task-created Android emulator should expose audio output.
///
/// Audio is enabled by default. Set `EWE_ANDROID_MUTE=1` or
/// `EWE_ANDROID_AUDIO=0` to disable emulator audio.
///
/// # Errors
/// Returns an error when an audio setting is not a boolean value.
pub fn android_audio_enabled(options: &Options) -> Result<bool, TaskError> {
    let value = options
        .get("EWE_ANDROID_MUTE")
        .map_or_else(|| options.get("EWE_ANDROID_AUDIO"), Some);
    let Some(value) = value else { return Ok(true) };
    let value = value
        .to_str()
        .ok_or_else(|| TaskError::operation("Invalid Android audio setting"))?;
    match value.to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" | "on" => Ok(options.get("EWE_ANDROID_MUTE").is_none()),
        "0" | "false" | "no" | "off" => Ok(options.get("EWE_ANDROID_MUTE").is_some()),
        _ => Err(TaskError::operation(
            "Android audio setting must be boolean",
        )),
    }
}

/// Apply the shared Android emulator audio policy to a command.
#[must_use]
pub fn with_android_audio(command: ProcessCommand, enabled: bool) -> ProcessCommand {
    if enabled {
        command
    } else {
        command.arg("-no-audio")
    }
}

/// Read bounded text from a host command.
///
/// # Errors
/// Returns command failures and invalid UTF-8 output.
pub async fn text(ctx: &TaskContext, cmd: ProcessCommand) -> Result<String, TaskError> {
    Ok(String::from_utf8(query(ctx, cmd).await?)
        .map_err(TaskError::operation)?
        .trim()
        .to_string())
}

/// Wait until the deadline or task cancellation.
///
/// # Errors
/// Returns cancellation, clock range, or missing timer errors.
pub async fn sleep(ctx: &TaskContext, duration: Duration) -> TaskResult {
    let host = ctx.context();
    let deadline = host
        .clock()
        .now()
        .checked_add(duration)
        .ok_or_else(|| TaskError::operation("Timer deadline exceeds the clock range"))?;
    let timer = host
        .require_env()
        .map_err(TaskError::operation)?
        .timer()
        .ok_or_else(|| TaskError::operation("the host installed no timer"))?;
    let wait = async {
        timer.sleep_until(host.clone(), deadline).await;
        Ok(())
    };
    let cancelled = async {
        ctx.cancellation().cancelled().await;
        Err(TaskError::Cancelled)
    };
    futures_lite::future::race(wait, cancelled).await
}

/// Preserve errors from both the work and its cleanup.
///
/// # Errors
/// Returns either error, or both errors when both operations fail.
#[doc(hidden)]
pub fn cleanup(result: TaskResult, cleanup: TaskResult) -> TaskResult {
    match (result, cleanup) {
        (Err(e), Err(cleanup)) => Err(TaskError::Cleanup {
            source: Box::new(e),
            cleanup: Box::new(cleanup),
        }),
        (Err(e), _) | (_, Err(e)) => Err(e),
        _ => Ok(()),
    }
}
/// Run cleanup even if the task received cancellation.
///
/// # Errors
/// Returns failure from the cleanup command.
#[doc(hidden)]
pub async fn cleanup_command(ctx: &TaskContext, cmd: ProcessCommand) -> TaskResult {
    let env = ctx.require::<TaskEnv>()?;
    env.process
        .run(cmd, env.output.clone(), Cancellation::new())
        .await
}

/// Keep a process alive while the supplied work runs.
///
/// # Errors
/// Returns work, process, or cleanup errors.
#[doc(hidden)]
pub async fn background(
    ctx: &TaskContext,
    cmd: ProcessCommand,
    output: Arc<dyn TaskOutput>,
    work: impl Future<Output = TaskResult>,
) -> TaskResult {
    let env = ctx.require::<TaskEnv>()?;
    let stop = Cancellation::new();
    let child = env.process.run(cmd, output, stop.clone());
    let next = select(child, Box::pin(work)).await;
    match next {
        Either::Left((result, work)) => {
            ctx.cancellation().cancel();
            let cleanup_result = work.await;
            let result = result.and_then(|()| {
                Err(TaskError::operation(
                    "A background process exited before the test finished",
                ))
            });
            match cleanup_result {
                Err(TaskError::Cancelled) => result,
                other => cleanup(result, other),
            }
        }
        Either::Right((result, child)) => {
            stop.cancel();
            let ended = match child.await {
                Err(TaskError::Cancelled) | Ok(()) => Ok(()),
                other => other,
            };
            cleanup(result, ended)
        }
    }
}

/// Probe until the condition succeeds or the deadline passes.
///
/// # Errors
/// Returns a probe error, cancellation, or a timeout.
#[doc(hidden)]
pub async fn wait_for<F, Fut>(
    ctx: &TaskContext,
    timeout: Duration,
    delay: Duration,
    description: &str,
    mut probe: F,
) -> TaskResult
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<bool, TaskError>>,
{
    let clock = ctx.context().clock();
    let start = clock.elapsed();
    while clock.elapsed().saturating_sub(start) < timeout {
        match probe().await {
            Ok(true) => return Ok(()),
            Ok(false) | Err(TaskError::Exit { .. }) => {}
            Err(error) => return Err(error),
        }
        sleep(ctx, delay).await?;
    }
    Err(TaskError::operation(format!(
        "Timed out waiting for {description}"
    )))
}

/// Make a command for the configured simulator control tool.
#[doc(hidden)]
#[must_use]
pub fn sim(env: &NativeBuildEnv, root: &Path) -> ProcessCommand {
    if let Some(exe) = env.devices.get("EWE_SIMCTL_BIN") {
        env.apple_command(root, exe)
    } else {
        env.apple_command(root, "xcrun").arg("simctl")
    }
}

struct ServerOutput {
    output: Arc<dyn TaskOutput>,
    ready: async_channel::Sender<String>,
    line: Mutex<Vec<u8>>,
    limit: usize,
    prefix: String,
}
impl TaskOutput for ServerOutput {
    fn write<'a>(&'a self, stream: OutputStream, bytes: &'a [u8]) -> BoxFuture<'a, io::Result<()>> {
        Box::pin(async move {
            if stream == OutputStream::Stdout && !self.ready.is_closed() {
                let mut line = self
                    .line
                    .lock()
                    .map_err(|_| io::Error::other("Server output is unavailable"))?;
                for &b in bytes {
                    if b == b'\n' {
                        if let Ok(s) = std::str::from_utf8(&line) {
                            if let Some(port) = s
                                .trim_end()
                                .strip_prefix(&self.prefix)
                                .and_then(|s| s.strip_suffix('/'))
                                .and_then(|s| s.parse::<u16>().ok())
                            {
                                if port != 0 {
                                    let _ = self.ready.try_send(format!("http://127.0.0.1:{port}"));
                                    self.ready.close();
                                }
                            }
                        }
                        line.clear();
                    } else if line.len() < self.limit {
                        line.push(b);
                    }
                }
            }
            self.output.write(stream, bytes).await
        })
    }
    fn flush(&self) -> BoxFuture<'_, io::Result<()>> {
        self.output.flush()
    }
}

/// Run work after a local server reports its loopback address.
///
/// # Errors
/// Returns server, work, or cleanup errors.
#[doc(hidden)]
pub async fn loopback_server<F, Fut>(
    ctx: &TaskContext,
    cmd: ProcessCommand,
    prefix: &str,
    work: F,
) -> TaskResult
where
    F: FnOnce(String) -> Fut,
    Fut: Future<Output = TaskResult>,
{
    let (ready, address) = async_channel::bounded(1);
    let env = ctx.require::<NativeBuildEnv>()?;
    let sink = Arc::new(ServerOutput {
        output: ctx.require::<TaskEnv>()?.output.clone(),
        ready,
        line: Mutex::new(Vec::new()),
        limit: env.query_bytes(),
        prefix: prefix.into(),
    });
    background(ctx, cmd, sink, async {
        let wait = async { address.recv().await.map_err(TaskError::operation) };
        let deadline = async {
            sleep(ctx, env.server_wait()).await?;
            Err(TaskError::operation(
                "The server did not report a loopback address",
            ))
        };
        let url = futures_lite::future::race(wait, deadline).await?;
        work(url).await
    })
    .await
}

/// Save a successful server response that has a body.
///
/// # Errors
/// Returns a command or file error, or an error for an empty response.
#[doc(hidden)]
pub async fn fetch_nonempty(ctx: &TaskContext, url: &str, file: &Path) -> TaskResult {
    ctx.exec(
        ProcessCommand::new("curl")
            .args([
                "--fail",
                "--silent",
                "--show-error",
                "--max-time",
                "5",
                url,
                "-o",
            ])
            .arg(file),
    )
    .await?;
    if std::fs::metadata(file).map_err(TaskError::operation)?.len() == 0 {
        return Err(TaskError::operation(
            "The test server returned an empty frame",
        ));
    }
    Ok(())
}
