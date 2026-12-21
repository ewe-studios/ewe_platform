//! Check the kernel support for the requested `io_uring` test tier.

#[cfg(feature = "uring")]
use foundation_nativeapis::native::poll::probe;

/// What the caller needs from this kernel.
///
/// The test suites use different kernel features. Each binary can omit one variant.
#[cfg(feature = "uring")]
#[allow(dead_code)]
#[derive(Clone, Copy)]
pub enum Requires {
    /// Any `io_uring` support. The readiness tier does not need completion mode.
    IoUring,
    /// The completion tier (`IORING_OP_RECV`, `IORING_OP_SEND`, ...).
    Completion,
}

/// Whether the running kernel lacks what `requires` asks for, so the caller
/// must skip its test.
///
/// A local machine without `io_uring` skips with one line. An environment that
/// sets `EWE_REQUIRE_IO_URING=1` expects `io_uring`, so the test fails with the
/// reason instead.
#[cfg(feature = "uring")]
#[must_use]
pub fn io_uring_missing(what: &str, requires: Requires) -> bool {
    let promised = std::env::var("EWE_REQUIRE_IO_URING").as_deref() == Ok("1");
    match probe::probe() {
        Ok(caps) if matches!(requires, Requires::IoUring) || caps.supports_completion() => false,
        Ok(caps) => {
            assert!(
                !promised,
                "EWE_REQUIRE_IO_URING=1 but the kernel lacks the completion tier ({what}: {caps})"
            );
            eprintln!("skipping {what}: the kernel lacks the completion tier ({caps})");
            true
        }
        Err(e) => {
            assert!(
                !promised,
                "EWE_REQUIRE_IO_URING=1 but `io_uring` is unavailable ({what}: {e})"
            );
            eprintln!("skipping {what}: `io_uring` is unavailable ({e})");
            true
        }
    }
}
