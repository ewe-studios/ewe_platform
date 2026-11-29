//! The `SimDriver` fixture tests (feature 11, issue #1388).
//!
//! The per-launch driver gives every launch its own substrate. `attach` must
//! return the substrate of the launch that the record names, not the shared
//! substrate, because the shared one was never launched.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use foundation_context::{Clock, Ctx};
use foundation_core::valtron::Stream;
use foundation_sandbox::shared::control::testing::{AttachMode, SimDriver, SubstrateOp};
use foundation_sandbox::shared::control::SandboxState;
use foundation_sandbox::shared::driver::{SandboxDriver, SlaveEndpoint, StoredRecord, Substrate};
use foundation_sandbox::shared::ids::{DriverId, SandboxId};
use foundation_sandbox::shared::spec::{RootFs, SandboxSpec};

use super::support;

/// One record that names `endpoint`.
fn record(ctx: &Ctx, endpoint: SlaveEndpoint) -> StoredRecord {
    StoredRecord {
        id: SandboxId::generate(ctx),
        driver: DriverId::Firecracker,
        spec: SandboxSpec::new(RootFs::ContainerImage("sim".to_string())),
        state: SandboxState::Ready,
        created_unix_ms: 0,
        expires_at_unix_ms: None,
        endpoint: Some(endpoint),
        manifest: None,
    }
}

/// Starts one sandbox and gives its substrate.
fn launch(driver: &SimDriver, ctx: &Ctx) -> Substrate {
    let id = SandboxId::generate(ctx);
    let spec = SandboxSpec::new(RootFs::ContainerImage("sim".to_string()));
    let deadline = ctx.clock().now() + Duration::from_secs(30);
    driver
        .launch(ctx.clone(), id, spec, deadline)
        .find_map(|item| match item {
            Stream::Next(result) => Some(result),
            _ => None,
        })
        .expect("a launch result")
        .expect("the substrate starts")
}

/// `attach` returns the substrate of the launch that the record names.
#[test]
fn attach_returns_the_per_launch_substrate() {
    let _serial = support::serial();
    let (ctx, _clock) = support::ctx(51);
    let driver = Arc::new(
        SimDriver::new(DriverId::Firecracker)
            .with_substrate_per_launch()
            .with_attach(AttachMode::Found),
    );
    let first = launch(&driver, &ctx);
    let second = launch(&driver, &ctx);
    assert_ne!(
        first.endpoint, second.endpoint,
        "each launch has its own endpoint"
    );
    assert_eq!(driver.substrates().len(), 2, "one substrate per launch");

    let first_attached =
        support::block_on(driver.attach(ctx.clone(), &record(&ctx, first.endpoint.clone())))
            .expect("the first attach")
            .expect("the first launch is found");
    support::block_on(first_attached.handle.terminate(Duration::ZERO))
        .expect("the first terminate");

    let substrates = driver.substrates();
    assert_eq!(
        substrates[0].op_count(SubstrateOp::Terminate),
        1,
        "the first record attaches to the first launch"
    );
    assert_eq!(
        substrates[1].op_count(SubstrateOp::Terminate),
        0,
        "the second launch did not stop"
    );

    let second_attached =
        support::block_on(driver.attach(ctx.clone(), &record(&ctx, second.endpoint.clone())))
            .expect("the second attach")
            .expect("the second launch is found");
    support::block_on(second_attached.handle.terminate(Duration::ZERO))
        .expect("the second terminate");

    let substrates = driver.substrates();
    assert_eq!(
        substrates[0].op_count(SubstrateOp::Terminate),
        1,
        "the first launch stopped one time"
    );
    assert_eq!(
        substrates[1].op_count(SubstrateOp::Terminate),
        1,
        "the second record attaches to the second launch"
    );

    // An endpoint that no launch made has no substrate to attach.
    let unknown = SlaveEndpoint::Unix {
        path: PathBuf::from("/tmp/sim-slave-99.sock"),
    };
    assert!(
        support::block_on(driver.attach(ctx.clone(), &record(&ctx, unknown)))
            .expect("the unknown attach")
            .is_none(),
        "an unlaunched endpoint does not attach"
    );
}
