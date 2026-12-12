mod assembler_tests;
mod batch_writer_tests;
mod decoder_tests;
mod echo_tests;
mod error_tests;
mod frame_tests;
mod handshake_tests;
mod idle_timeout_tests;
mod message_tests;
mod reconnecting_task_tests;
mod reconnection_tests;
mod send_wake_tests;
mod server_task_tests;
mod server_tests;
mod subprotocol_tests;
mod task_tests;
mod timer_readiness_tests;

/// A context with the injected effects for the handshake key.
pub(crate) fn test_ctx() -> foundation_context::Ctx {
    let ctx = foundation_context::Ctx::host();
    ctx.store(foundation_core::env::simulated(&ctx, 1).expect("simulated env"));
    ctx
}
