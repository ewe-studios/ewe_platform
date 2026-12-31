//! Exchange test commands and observations with an iPhone simulator.

use std::{
    collections::VecDeque,
    future::Future,
    path::Path,
    pin::Pin,
    sync::{Arc, Condvar, Mutex, PoisonError},
    time::{Duration, Instant},
};

use foundation_netio::shared::http::SendSafeBody;
use foundation_tasks::{ProcessCommand, TaskError, TaskResult};
use foundation_testing::http::{HttpResponse, TestHttpServer};
use serde::de::DeserializeOwned;

use crate::tasks::device::ios::Simulator;

pub use super::ios_driver::{
    capture_stall_diagnostics, find_recent_ips_crash_summary, parse_ips_crash_report,
    patch_xctestrun_attachment_policy, prepare_xctestrun_for_session, BackboarddTouchWatch,
    DroppedTouchEvent, IosAcceptanceBridge, IosCommand, IosCommandResponse, IosDriverConfig,
    IosElementFrame, IosElementState, IosFailureDiagnosticBundle, IosRelaunchConfig,
    IosStallDiagnostics, IpsCrashSummary,
};

/// Default maximum response body size for `Mailbox` JSON observations (1 MiB,
/// matching common server request-body defaults such as nginx `client_max_body_size`).
pub const DEFAULT_MAILBOX_MAX_RESPONSE_BYTES: usize = 1024 * 1024;

/// Default long-poll wait duration for `/next` command fetches (250 milliseconds).
pub const DEFAULT_MAILBOX_LONG_POLL_TIMEOUT: Duration = Duration::from_millis(250);

/// Configuration for [`Mailbox`] payload limits and long-poll wakeup timing.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct MailboxConfig {
    /// Maximum JSON observation payload size in bytes (default: 1 MiB).
    pub max_response_bytes: usize,
    /// Maximum duration `/next` waits for an incoming command before replying `"wait"` (default: 250ms).
    pub long_poll_timeout: Duration,
}

impl Default for MailboxConfig {
    fn default() -> Self {
        Self {
            max_response_bytes: DEFAULT_MAILBOX_MAX_RESPONSE_BYTES,
            long_poll_timeout: DEFAULT_MAILBOX_LONG_POLL_TIMEOUT,
        }
    }
}

impl MailboxConfig {
    /// Override the maximum observation response size in bytes.
    #[must_use]
    pub const fn with_max_response_bytes(mut self, max_bytes: usize) -> Self {
        self.max_response_bytes = max_bytes;
        self
    }

    /// Override the long-poll wait timeout for `/next`.
    #[must_use]
    pub const fn with_long_poll_timeout(mut self, timeout: Duration) -> Self {
        self.long_poll_timeout = timeout;
        self
    }
}

/// A loopback service for one `XCTest` case.
pub struct Mailbox<T> {
    server: TestHttpServer,
    commands: Arc<(Mutex<VecDeque<String>>, Condvar)>,
    observations: async_channel::Receiver<T>,
}

impl<T: DeserializeOwned + Send + 'static> Default for Mailbox<T> {
    fn default() -> Self {
        Self::with_config(MailboxConfig::default())
    }
}

impl<T: DeserializeOwned + Send + 'static> Mailbox<T> {
    /// Create a loopback mailbox with a configurable maximum observation payload size.
    #[must_use]
    pub fn with_max_response_bytes(max_response_bytes: usize) -> Self {
        Self::with_config(MailboxConfig::default().with_max_response_bytes(max_response_bytes))
    }

    /// Create a loopback mailbox with explicit payload and long-poll configuration.
    #[must_use]
    pub fn with_config(config: MailboxConfig) -> Self {
        let (send, observations) = async_channel::unbounded();
        let commands = Arc::new((Mutex::new(VecDeque::new()), Condvar::new()));
        let queue_pair = Arc::clone(&commands);
        let max_bytes = config.max_response_bytes.max(1);
        let long_poll = config.long_poll_timeout;
        let server = TestHttpServer::with_response(move |request| {
            let path = request.path.url.as_str();
            match path {
                "/next" => {
                    let (lock, condvar) = &*queue_pair;
                    let mut guard = lock.lock().unwrap_or_else(PoisonError::into_inner);
                    if let Some(cmd) = guard.pop_front() {
                        return HttpResponse::ok(cmd);
                    }
                    if !long_poll.is_zero() {
                        let deadline = Instant::now() + long_poll;
                        while guard.is_empty() {
                            let Some(remaining) = deadline.checked_duration_since(Instant::now())
                            else {
                                break;
                            };
                            let (next_guard, wait_res) = condvar
                                .wait_timeout(guard, remaining)
                                .unwrap_or_else(PoisonError::into_inner);
                            guard = next_guard;
                            if wait_res.timed_out() {
                                break;
                            }
                        }
                    }
                    HttpResponse::ok(guard.pop_front().unwrap_or_else(|| "wait".to_owned()))
                }
                "/finished" => HttpResponse::ok("finished"),
                "/observed" => {
                    let payload: &[u8] = match &request.body {
                        SendSafeBody::Bytes(bytes) => bytes.as_slice(),
                        SendSafeBody::Text(text) => text.as_bytes(),
                        SendSafeBody::None
                        | SendSafeBody::LineFeedStream(_)
                        | SendSafeBody::Stream(_)
                        | SendSafeBody::ChunkedStream(_)
                        | SendSafeBody::SseStream(_) => {
                            return HttpResponse::status(400, "Missing observation body");
                        }
                    };
                    if payload.len() > max_bytes {
                        return HttpResponse::status(413, "Observation exceeds max_response_bytes");
                    }
                    let Some(value) = serde_json::from_slice::<T>(payload).ok() else {
                        return HttpResponse::status(400, "Invalid observation JSON");
                    };
                    match send.try_send(value) {
                        Ok(()) => HttpResponse::ok("recorded"),
                        Err(_) => HttpResponse::status(410, "The test session has ended"),
                    }
                }
                _ => {
                    let Some(report) = path.strip_prefix("/observed-") else {
                        return HttpResponse::status(404, "Unknown request");
                    };
                    let Some((_, payload)) = report.split_once('/') else {
                        return HttpResponse::status(400, "Missing observation");
                    };
                    let Some(bytes) = hex::decode(payload).ok() else {
                        return HttpResponse::status(400, "Invalid observation hex");
                    };
                    if bytes.len() > max_bytes {
                        return HttpResponse::status(413, "Observation exceeds max_response_bytes");
                    }
                    let Some(value) = serde_json::from_slice::<T>(&bytes).ok() else {
                        return HttpResponse::status(400, "Invalid observation");
                    };
                    match send.try_send(value) {
                        Ok(()) => HttpResponse::ok("recorded"),
                        Err(_) => HttpResponse::status(410, "The test session has ended"),
                    }
                }
            }
        });
        Self {
            server,
            commands,
            observations,
        }
    }
}

impl<T> Mailbox<T> {
    /// Return the address for the `XCTest` command service.
    #[must_use]
    pub fn address(&self) -> String {
        self.server.url("")
    }

    /// Push one command onto the mailbox queue and wake any waiting `/next` long-poll.
    pub fn enqueue_command_for_test(&self, command: impl Into<String>) {
        let (lock, condvar) = &*self.commands;
        lock.lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push_back(command.into());
        condvar.notify_one();
    }

    /// Run the simulator test while its host requests observations.
    #[must_use]
    pub fn start(self, simulator: Simulator, command: ProcessCommand) -> TestSession<T> {
        let (done, finished) = async_channel::bounded(1);
        let runner = Box::pin(simulator.clone().supervise(command, async move {
            finished.recv().await.map_err(TaskError::operation)?;
            Ok(())
        }));
        TestSession {
            mailbox: self,
            done,
            runner: Some(runner),
            simulator,
        }
    }
}

/// One running simulator test and its command service.
pub struct TestSession<T> {
    mailbox: Mailbox<T>,
    done: async_channel::Sender<()>,
    runner: Option<Pin<Box<dyn Future<Output = TaskResult> + Send>>>,
    simulator: Simulator,
}

/// Select attachments to export after a successful simulator test.
pub struct AttachmentExport<'a> {
    /// Result bundle produced by the simulator test.
    pub result_bundle: &'a Path,
    /// Directory where Xcode writes the attachments and their manifest.
    pub directory: &'a Path,
    /// Pattern that selects attachment names.
    pub filter: &'a str,
}

impl<T> TestSession<T> {
    /// Request an observation from the running simulator.
    ///
    /// # Errors
    /// Returns a runner failure or a closed observation stream.
    pub async fn request(&mut self, command: &str) -> Result<T, TaskError> {
        let runner = self
            .runner
            .as_mut()
            .ok_or_else(|| TaskError::operation("The simulator test has ended"))?;
        {
            let (lock, condvar) = &*self.mailbox.commands;
            lock.lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push_back(command.to_owned());
            condvar.notify_one();
        }
        let observations = &self.mailbox.observations;
        match futures_lite::future::race(async { Ok(observations.recv().await) }, async {
            Err(runner.as_mut().await)
        })
        .await
        {
            Ok(value) => value.map_err(TaskError::operation),
            Err(status) => {
                self.runner = None;
                status?;
                Err(TaskError::operation(
                    "The simulator exited before the observation",
                ))
            }
        }
    }

    /// Ask `XCTest` to finish and wait for the result.
    ///
    /// # Errors
    /// Returns a runner or completion channel error.
    pub async fn finish(self) -> TaskResult {
        self.finish_with_attachments(None).await
    }

    /// Ask `XCTest` to finish, wait for the result, and export requested attachments.
    ///
    /// # Errors
    /// Returns a runner, completion channel, or attachment export error.
    pub async fn finish_with_attachments(
        mut self,
        export: Option<AttachmentExport<'_>>,
    ) -> TaskResult {
        let Some(runner) = self.runner.take() else {
            return Ok(());
        };
        {
            let (lock, condvar) = &*self.mailbox.commands;
            lock.lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push_back("finish".into());
            condvar.notify_one();
        }
        self.done.send(()).await.map_err(TaskError::operation)?;
        runner.await?;
        if let Some(export) = export {
            self.simulator
                .export_attachments(export.directory, export.result_bundle, export.filter)
                .await?;
        }
        Ok(())
    }
}
