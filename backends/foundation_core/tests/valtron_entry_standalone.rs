#![cfg(all(feature = "valtron", not(target_family = "wasm")))]

//! Isolated tests for standalone and nested `#[valtron]` entry points.
//!
//! This test binary runs independently of `tests/mod.rs` and serializes its
//! cases so no other `#[valtron_test]` runs concurrently in the same process.
//! That lets each test verify pool initialization before entry and pool
//! teardown after exit under `--features multi`.

use core::future::Future;
use core::pin::Pin;
use core::task::{Context, Poll};

use foundation_context::Ctx;
use foundation_core::valtron::{
    initialize_pool, is_pool_initialized, sync_one, valtron, valtron_test, TaskIterator, TaskStatus,
};
use serial_test::serial;

struct CountingTask {
    max: usize,
    current: usize,
}

impl TaskIterator for CountingTask {
    type Ready = usize;
    type Pending = ();

    fn next_status(&mut self, _ctx: Ctx) -> Option<TaskStatus<Self::Ready, Self::Pending>> {
        if self.current >= self.max {
            return None;
        }
        self.current += 1;
        Some(TaskStatus::Ready(self.current))
    }
}

fn run_counting_task() -> Vec<usize> {
    sync_one(CountingTask { max: 3, current: 0 }).expect("engine must be initialized")
}

struct YieldOnce(bool);

impl Future for YieldOnce {
    type Output = u32;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        if self.0 {
            Poll::Ready(7)
        } else {
            self.0 = true;
            cx.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

#[valtron(seed = 7, threads = 3)]
fn standalone_sync_entry() -> Vec<usize> {
    assert!(is_pool_initialized());
    run_counting_task()
}

#[valtron(seed = 5, threads = 3)]
async fn standalone_async_entry() -> u32 {
    assert!(is_pool_initialized());
    YieldOnce(false).await + core::future::ready(1u32).await
}

#[valtron(ctx = ctx.clone(), threads = 3)]
fn standalone_entry_with_arguments(ctx: Ctx, command: String) -> String {
    assert!(is_pool_initialized());
    assert!(ctx.get::<foundation_core::env::Env>().is_some());
    assert_eq!(run_counting_task(), vec![1, 2, 3]);
    command
}

#[valtron(seed = 11, threads = 3)]
fn outer_valtron_calls_nested_entries() -> (Vec<usize>, u32, Vec<usize>) {
    assert!(is_pool_initialized());
    let sync_out = standalone_sync_entry();
    assert!(is_pool_initialized());
    let async_out = standalone_async_entry();
    assert!(is_pool_initialized());
    let after_out = run_counting_task();
    (sync_out, async_out, after_out)
}

#[test]
#[serial]
fn standalone_valtron_sync_initializes_and_shuts_down_cleanly() {
    std::thread::spawn(|| {
        assert!(!is_pool_initialized());
        assert_eq!(standalone_sync_entry(), vec![1, 2, 3]);
        #[cfg(feature = "multi")]
        assert!(
            !is_pool_initialized(),
            "standalone #[valtron] must shut down the pool it started"
        );
    })
    .join()
    .expect("test thread must not panic");
}

#[test]
#[serial]
fn standalone_valtron_async_initializes_and_shuts_down_cleanly() {
    std::thread::spawn(|| {
        assert!(!is_pool_initialized());
        assert_eq!(standalone_async_entry(), 8);
        #[cfg(feature = "multi")]
        assert!(
            !is_pool_initialized(),
            "standalone async #[valtron] must shut down the pool it started"
        );
    })
    .join()
    .expect("test thread must not panic");
}

#[test]
#[serial]
fn standalone_valtron_with_ctx_and_arguments_initializes_and_shuts_down_cleanly() {
    std::thread::spawn(|| {
        assert!(!is_pool_initialized());
        assert_eq!(
            standalone_entry_with_arguments(Ctx::host(), String::from("serve")),
            "serve"
        );
        #[cfg(feature = "multi")]
        assert!(
            !is_pool_initialized(),
            "standalone #[valtron] with arguments must shut down the pool it started"
        );
    })
    .join()
    .expect("test thread must not panic");
}

#[test]
#[serial]
fn nested_valtron_inside_outer_valtron_does_not_deadlock_or_tear_down_outer_pool() {
    std::thread::spawn(|| {
        assert!(!is_pool_initialized());
        let (sync_out, async_out, after_out) = outer_valtron_calls_nested_entries();
        assert_eq!(sync_out, vec![1, 2, 3]);
        assert_eq!(async_out, 8);
        assert_eq!(after_out, vec![1, 2, 3]);
        #[cfg(feature = "multi")]
        assert!(
            !is_pool_initialized(),
            "outer #[valtron] must shut down the pool after returning"
        );
    })
    .join()
    .expect("test thread must not panic");
}

#[test]
#[serial]
fn nested_valtron_inside_manual_initialize_pool_leaves_outer_pool_alive() {
    std::thread::spawn(|| {
        assert!(!is_pool_initialized());
        {
            let _guard = initialize_pool(21, Some(3));
            assert!(is_pool_initialized());
            assert_eq!(standalone_sync_entry(), vec![1, 2, 3]);
            assert!(is_pool_initialized());
            assert_eq!(standalone_async_entry(), 8);
            assert!(is_pool_initialized());
            assert_eq!(run_counting_task(), vec![1, 2, 3]);
        }
        #[cfg(feature = "multi")]
        assert!(
            !is_pool_initialized(),
            "dropping the outer PoolGuard must shut down the pool"
        );
    })
    .join()
    .expect("test thread must not panic");
}

#[valtron_test]
#[serial]
fn valtron_test_preserves_lifecycle_behavior() {
    assert!(is_pool_initialized());
    assert_eq!(run_counting_task(), vec![1, 2, 3]);
}
