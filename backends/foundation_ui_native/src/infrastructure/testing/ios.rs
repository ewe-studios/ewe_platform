//! Exchange test commands and observations with an iPhone simulator.

use std::{
    collections::VecDeque,
    future::Future,
    path::Path,
    pin::Pin,
    sync::{Arc, Mutex, PoisonError},
};

use foundation_tasks::{ProcessCommand, TaskError, TaskResult};
use foundation_testing::http::{HttpResponse, TestHttpServer};
use serde::de::DeserializeOwned;

use crate::tasks::device::ios::Simulator;

/// A loopback service for one `XCTest` case.
pub struct Mailbox<T> {
    server: TestHttpServer,
    commands: Arc<Mutex<VecDeque<String>>>,
    observations: async_channel::Receiver<T>,
}

impl<T: DeserializeOwned + Send + 'static> Default for Mailbox<T> {
    fn default() -> Self {
        let (send, observations) = async_channel::unbounded();
        let commands = Arc::new(Mutex::new(VecDeque::new()));
        let queue = Arc::clone(&commands);
        let server = TestHttpServer::with_response(move |request| {
            let path = request.path.url.as_str();
            match path {
                "/next" => HttpResponse::ok(
                    queue
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .pop_front()
                        .unwrap_or_else(|| "wait".to_owned()),
                ),
                "/finished" => HttpResponse::ok("finished"),
                _ => {
                    let Some(report) = path.strip_prefix("/observed-") else {
                        return HttpResponse::status(404, "Unknown request");
                    };
                    let Some((_, payload)) = report.split_once('/') else {
                        return HttpResponse::status(400, "Missing observation");
                    };
                    let Some(value) = hex::decode(payload)
                        .ok()
                        .and_then(|bytes| serde_json::from_slice::<T>(&bytes).ok())
                    else {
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
        self.mailbox
            .commands
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push_back(command.to_owned());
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
        self.mailbox
            .commands
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push_back("finish".into());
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
