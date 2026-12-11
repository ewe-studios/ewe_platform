use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};

use foundation_context::Ctx;
use foundation_tasks::{
    Cancellation, ProcessCommand, TaskContext, TaskEnv, TaskError, TaskOutput, TaskProcess,
    TaskResult,
};
use foundation_ui_native::tasks::{
    device::ios::{destination_id, Simulator},
    NativeBuildEnv,
};
use futures_util::future::BoxFuture;

struct SimulatorProcess {
    stopped: Arc<AtomicBool>,
}

impl TaskProcess for SimulatorProcess {
    fn run(
        &self,
        _command: ProcessCommand,
        _output: Arc<dyn TaskOutput>,
        cancellation: Cancellation,
    ) -> BoxFuture<'_, TaskResult> {
        let stopped = Arc::clone(&self.stopped);
        Box::pin(async move {
            cancellation.cancelled().await;
            stopped.store(true, Ordering::Release);
            Err(TaskError::Cancelled)
        })
    }
}

#[test]
fn simulator_destination_requires_a_nonempty_identifier() {
    assert!(matches!(
        destination_id("platform=iOS Simulator,id=SIM-123,name=iPhone"),
        Ok("SIM-123")
    ));
    assert!(destination_id("platform=iOS Simulator,name=iPhone").is_err());
    assert!(destination_id("platform=iOS Simulator,id=").is_err());
}

#[foundation_core::valtron::valtron_test]
async fn observation_failure_stops_the_simulator_process() {
    let host = Ctx::host();
    foundation_core::env::install(&host, foundation_core::env::system).unwrap();
    host.store(NativeBuildEnv::new(".".into()));
    let stopped = Arc::new(AtomicBool::new(false));
    let output = TaskEnv::native(&host).output;
    host.store(TaskEnv {
        process: Arc::new(SimulatorProcess {
            stopped: Arc::clone(&stopped),
        }),
        output,
        cancellation: Cancellation::new(),
    });
    let simulator = Simulator::new(TaskContext::new(host), "platform=iOS Simulator,id=SIM-123");
    let result = simulator
        .supervise(ProcessCommand::new("xcodebuild"), async {
            Err(TaskError::operation("observation failed"))
        })
        .await;
    assert!(result
        .unwrap_err()
        .to_string()
        .contains("observation failed"));
    assert!(stopped.load(Ordering::Acquire));
}
