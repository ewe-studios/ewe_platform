//! The slave process of the tests.
//!
//! A libtest test cannot serve as the slave's process. The harness starts a
//! thread before the test runs, so the signal mask of the process's main thread
//! stays clear. `SIGCHLD` can go to that thread and the `signalfd` misses it,
//! and then the reaper never collects a child. This program blocks `SIGCHLD`
//! as its first statement, before any thread starts, as the slave needs.
//!
//! `tests/slave/support.rs` starts it with `CARGO_BIN_EXE_slave_test_driver`.

#[cfg(target_os = "linux")]
fn main() {
    use foundation_sandbox::native::slave::{
        block_sigchld, run, ListenAddr, SlaveArgs, SlaveRuntimeConfig,
    };

    block_sigchld().expect("the slave blocks SIGCHLD");
    let ctx = foundation_context::Ctx::host();
    foundation_core::env::install(&ctx, foundation_core::env::system)
        .expect("the test process supplies the slave environment");
    #[cfg(feature = "testing")]
    if let Some(path) = std::env::var_os("EWE_TEST_SLAVE_LAUNCH_GATE") {
        install_launch_gate(&ctx, path.into());
    }
    let socket = std::env::var("EWE_SLAVE_SOCKET").expect("EWE_SLAVE_SOCKET is set");
    let plain_root = std::env::var("EWE_SLAVE_PLAIN_ROOT").unwrap_or_else(|_| "/".to_string());
    let threads: usize = std::env::var("EWE_SLAVE_THREADS")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(8);
    let socket_mode = std::env::var("EWE_SLAVE_SOCKET_MODE")
        .ok()
        .and_then(|value| u32::from_str_radix(value.trim_start_matches("0o"), 8).ok())
        .unwrap_or(0o600);
    ctx.store(SlaveRuntimeConfig::default().with_pool_threads(threads));
    let args = SlaveArgs {
        listen: ListenAddr::Unix {
            path: socket.into(),
        },
        plain_root: plain_root.into(),
        socket_mode,
    };
    let code = run(ctx, args);
    std::process::exit(code);
}

#[cfg(all(target_os = "linux", feature = "testing"))]
fn install_launch_gate(ctx: &foundation_context::Ctx, directory: std::path::PathBuf) {
    use foundation_context::Duration;
    use foundation_sandbox::native::slave::exec::LaunchProbe;
    use std::sync::Arc;

    let gate_ctx = ctx.with_empty_map();
    ctx.store(LaunchProbe(Arc::new(move |pid| {
        let ctx = gate_ctx.clone();
        let directory = directory.clone();
        Box::pin(async move {
            let pending = directory.join("child-pid.tmp");
            std::fs::write(&pending, pid.to_string()).expect("write the launch gate process");
            std::fs::rename(pending, directory.join("child-pid"))
                .expect("announce the launch gate");
            let clock = ctx.clock();
            let deadline = clock.now() + Duration::from_secs(10);
            while !directory.join("release-launch").is_file() {
                assert!(
                    clock.now() < deadline,
                    "the test must release the launch gate"
                );
                foundation_core::valtron::timer::sleep_until(
                    clock.now() + Duration::from_millis(2),
                    &ctx,
                )
                .await;
            }
        })
    })));
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("the slave test driver needs Linux");
    std::process::exit(1);
}
