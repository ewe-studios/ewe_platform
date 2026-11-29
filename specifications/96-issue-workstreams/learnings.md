# Specification 96 learnings

## Set 2: wasm, HTTP and valtron

### #699: the task runner

The repair is smaller than the report suggests. The public macro import is
`futures_util::select_biased`; the private module path
`futures_util::future::select_biased` does not exist. The standard child
identifier is a number, so `pid()` returns `Option<u32>` and maps
`Child::id`.

The exit status arrives on one channel. The cleanup path must drain the pipes
first, then read that single status; a second read reports a false cleanup
failure. The `ChildOwner` value keeps the termination authority and releases
it only after the last possible group signal. A dropped run future therefore
terminates a silent child.

On macOS, a signal to a process group whose leader has exited returns
`EPERM`. The group identifier must stay reserved (`WNOWAIT`) until the owner
decides, and the leader state plus the real group membership decide whether
the case is safe to accept.

### #1084: the logger

The parsed request target keeps its query string. The separate query field
was gated by `include_query`, but the method and path line used the whole
target. Split the query off at the one place that formats the target. Test the
secret as a value, not only the `?` marker.

### #1199: the slow poll

The root cause is a loop that does not park. The synchronous body collector
walked a `Data::Retry` item with an empty arm. On a nonblocking response
socket the item repeats until bytes arrive, so one task poll holds a worker
for the whole body transfer. The same loop burned the wasm Worker central
processing unit (CPU) budget (#1357).

Two fixes are needed:

1. The collector now returns a typed would-block result on the first retry
   (`9d9f70482`, `4365225c0`).
2. The provider metadata lookup reads its body with the asynchronous collector
   (`collect_string_async`, `collect_bytes_bounded`). The lookup runs as a
   valtron task, so the poll parks and the worker is free. The same change
   allows the wasm lookup task to run again.

Do not raise a timeout. Measure the longest single poll of the lookup future;
a parked poll is milliseconds, a blocking poll is the body delay. On the old
code the red run measured 995.5 ms and the watchdog warned at 1,000,400
microseconds; on the fixed code the same test parses a one-second body with
every poll under 500 ms.

The group passes 20 of 20 runs. A loaded host can still push a blocking
socket poll just past the 100 ms warning line: one run logged 101.3 ms under
host load 845. That is the blocking response-head read, not the removed spin,
and it is filed as #1392.

### Keep the assertion on the logger's own target

The request builder traces the full target at TRACE (`.url_with_query`).
`tracing-test` with `no-env-filter` captures every crate, so a test that
searches all lines for the secret fails on that dependency line. Filter by
the logger target and file the builder leak separately (#1390).

### Test modules that link into two binaries

`tests/providers/mod.rs` is both the `provider_tests` root and a module of
`foundation_ai_tests`. The same fault-injection tests are named
`provider_fault_injection_tests::…` in the first binary and
`providers::provider_fault_injection_tests::…` in the second. The issue's
filter names the second form.
