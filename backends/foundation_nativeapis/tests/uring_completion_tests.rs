//! `io_uring` completion-mode read path (F43 — Decision 14 F4).
//!
//! WHY: completion mode changes who reads the socket. The kernel fills a buffer
//! from a registered pool and hands us the buffer id; the transport pops bytes
//! instead of calling `read(2)`. Everything about that is invisible from the
//! outside except through tests: the bytes must be right, the buffer must go
//! back to the pool when dropped, EOF and errors must still surface, and
//! non-socket fds must keep working on the poll path.
//!
//! WHAT: drives `uring_completion::Selector` directly over socketpairs and
//! pipes, asserting the delivery, the recycle protocol, and the fallbacks.
//!
//! HOW: a small buffer ring makes starvation reachable. Each test owns its
//! selector, so there is no shared-singleton coupling.
//!
//! The zero-`read()` acceptance criterion lives in
//! `uring_completion_syscall_tests.rs`, which counts syscalls with `ptrace`.

#![cfg(all(target_os = "linux", feature = "uring"))]

use std::io;
use std::os::fd::RawFd;
use std::time::{Duration, Instant};

use foundation_nativeapis::native::poll::sys::unix::selector::uring_completion::{
    Completion, Selector,
};
use foundation_nativeapis::{Events, Interest, Token};

mod common;

/// Skip a test when the running kernel lacks the completion tier.
///
/// Decision 14 makes this a documented fallback, not a failure: below the
/// 5.19/6.0 matrix the ladder selects readiness mode. Version numbers are never
/// consulted — the functional probe is the gate. With `EWE_REQUIRE_IO_URING=1`
/// the missing tier fails the test instead (CI).
macro_rules! require_completion_tier {
    () => {
        if common::io_uring_missing("completion tier", common::Requires::Completion) {
            return;
        }
    };
}

fn socketpair() -> (RawFd, RawFd) {
    let mut fds = [0 as libc::c_int; 2];
    // SAFETY: `fds` is a valid 2-element array for socketpair to fill.
    let rc = unsafe {
        libc::socketpair(
            libc::AF_UNIX,
            libc::SOCK_STREAM | libc::SOCK_CLOEXEC,
            0,
            fds.as_mut_ptr(),
        )
    };
    assert!(rc == 0, "socketpair: {}", io::Error::last_os_error());
    (fds[0], fds[1])
}

fn nonblocking_pipe() -> (RawFd, RawFd) {
    let mut fds = [0 as RawFd; 2];
    // SAFETY: `fds` is a valid 2-element array for pipe2 to fill.
    let rc = unsafe { libc::pipe2(fds.as_mut_ptr(), libc::O_CLOEXEC | libc::O_NONBLOCK) };
    assert!(rc == 0, "pipe2: {}", io::Error::last_os_error());
    (fds[0], fds[1])
}

fn write_all(fd: RawFd, data: &[u8]) {
    // SAFETY: writing `data.len()` bytes from a valid slice to an owned fd.
    let n = unsafe { libc::write(fd, data.as_ptr().cast(), data.len()) };
    assert_eq!(
        n,
        isize::try_from(data.len()).expect("Test payload fits in isize"),
        "write: {}",
        io::Error::last_os_error()
    );
}

fn close(fd: RawFd) {
    // SAFETY: `fd` is owned by the caller and not used again.
    unsafe { libc::close(fd) };
}

/// Poll until `token` yields completions, or the budget expires.
fn collect_completions(sel: &Selector, token: Token, budget: Duration) -> Vec<Completion> {
    let deadline = Instant::now() + budget;
    let mut events = Events::with_capacity(16);
    loop {
        events.clear();
        sel.poll(&mut events, Some(Duration::from_millis(25)))
            .expect("poll");
        let completions = sel.take_completions(token);
        if !completions.is_empty() {
            return completions;
        }
        if Instant::now() >= deadline {
            return Vec::new();
        }
    }
}

#[test]
fn kernel_delivers_socket_bytes_into_a_provided_buffer() {
    require_completion_tier!();

    let sel = Selector::new().expect("completion selector");
    let (a, b) = socketpair();
    let token = Token(1);

    sel.register_recv_fd(a, token, Interest::READABLE)
        .expect("register socket");
    write_all(b, b"hello completion");

    let completions = collect_completions(&sel, token, Duration::from_secs(2));
    assert_eq!(completions.len(), 1, "expected exactly one completion");

    match &completions[0] {
        Completion::Data(buf) => {
            assert_eq!(
                &buf[..],
                b"hello completion",
                "the kernel-filled buffer must carry the bytes the peer sent"
            );
        }
        other => panic!("expected Data, got {other:?}"),
    }

    sel.deregister_fd(a).expect("deregister");
    close(a);
    close(b);
}

#[test]
fn dropping_a_provided_buf_returns_it_to_the_pool() {
    require_completion_tier!();

    let sel = Selector::new().expect("completion selector");
    let (a, b) = socketpair();
    let token = Token(1);

    sel.register_recv_fd(a, token, Interest::READABLE)
        .expect("register socket");
    write_all(b, b"recycle me");

    let before = sel.bufring().recycle_count();
    let completions = collect_completions(&sel, token, Duration::from_secs(2));
    assert_eq!(completions.len(), 1);

    assert_eq!(
        sel.bufring().recycle_count(),
        before,
        "a buffer still held by a ProvidedBuf must not be back in the pool"
    );

    drop(completions);

    assert_eq!(
        sel.bufring().recycle_count(),
        before + 1,
        "dropping the ProvidedBuf must republish its buffer, or the pool drains \
         and the kernel starts answering -ENOBUFS"
    );

    sel.deregister_fd(a).expect("deregister");
    close(a);
    close(b);
}

#[test]
fn multishot_recv_delivers_successive_writes() {
    require_completion_tier!();

    let sel = Selector::new().expect("completion selector");
    let (a, b) = socketpair();
    let token = Token(1);

    sel.register_recv_fd(a, token, Interest::READABLE)
        .expect("register socket");

    for i in 0..4u8 {
        write_all(b, &[b'a' + i]);
        let completions = collect_completions(&sel, token, Duration::from_secs(2));
        assert_eq!(
            completions.len(),
            1,
            "write {i} produced {} completions; multishot must stay armed",
            completions.len()
        );
        match &completions[0] {
            Completion::Data(buf) => assert_eq!(&buf[..], &[b'a' + i]),
            other => panic!("write {i}: expected Data, got {other:?}"),
        }
    }

    sel.deregister_fd(a).expect("deregister");
    close(a);
    close(b);
}

#[test]
fn peer_close_surfaces_as_eof() {
    require_completion_tier!();

    let sel = Selector::new().expect("completion selector");
    let (a, b) = socketpair();
    let token = Token(1);

    sel.register_recv_fd(a, token, Interest::READABLE)
        .expect("register socket");
    close(b);

    let completions = collect_completions(&sel, token, Duration::from_secs(2));
    assert_eq!(
        completions.len(),
        1,
        "closing the peer must produce one completion"
    );
    assert!(
        matches!(completions[0], Completion::Eof),
        "a closed peer is EOF, not data or an error; got {:?}",
        completions[0]
    );

    sel.deregister_fd(a).expect("deregister");
    close(a);
}

#[test]
fn bytes_still_arrive_when_the_peer_closes_immediately_after_writing() {
    require_completion_tier!();

    let sel = Selector::new().expect("completion selector");
    let (a, b) = socketpair();
    let token = Token(1);

    sel.register_recv_fd(a, token, Interest::READABLE)
        .expect("register socket");
    write_all(b, b"last words");
    close(b);

    // Data and EOF may arrive in one drain or two; what must never happen is
    // losing the bytes because the close overtook them.
    let deadline = Instant::now() + Duration::from_secs(2);
    let mut all = Vec::new();
    let mut events = Events::with_capacity(16);
    while Instant::now() < deadline {
        events.clear();
        sel.poll(&mut events, Some(Duration::from_millis(25)))
            .expect("poll");
        all.extend(sel.take_completions(token));
        if all.iter().any(|c| matches!(c, Completion::Eof)) {
            break;
        }
    }

    let data: Vec<u8> = all
        .iter()
        .filter_map(|c| match c {
            Completion::Data(buf) => Some(buf.to_vec()),
            _ => None,
        })
        .flatten()
        .collect();

    assert_eq!(
        data, b"last words",
        "the bytes must survive an immediate close"
    );
    assert!(
        all.iter().any(|c| matches!(c, Completion::Eof)),
        "EOF must still be reported after the final data"
    );

    sel.deregister_fd(a).expect("deregister");
    close(a);
}

#[test]
fn non_socket_fds_fall_back_to_the_poll_path() {
    require_completion_tier!();

    let sel = Selector::new().expect("completion selector");
    let (r, w) = nonblocking_pipe();
    let token = Token(7);

    // A pipe is not a socket: RECV would fail with -ENOTSOCK, so the selector
    // must register it with multishot POLL_ADD instead.
    let armed = sel
        .register_recv_fd(r, token, Interest::READABLE)
        .expect("register pipe");
    assert!(!armed, "a pipe cannot take the RECV path");
    write_all(w, b"x");

    let deadline = Instant::now() + Duration::from_secs(2);
    let mut saw_readable = false;
    let mut events = Events::with_capacity(16);
    while Instant::now() < deadline && !saw_readable {
        events.clear();
        sel.poll(&mut events, Some(Duration::from_millis(25)))
            .expect("poll");
        saw_readable = events.iter().any(|e| e.token() == token && e.is_readable());
    }

    assert!(
        saw_readable,
        "a pipe must still report readable in completion mode"
    );
    assert!(
        sel.take_completions(token).is_empty(),
        "a poll-path fd has no kernel-filled buffers; the caller must read() it"
    );

    sel.deregister_fd(r).expect("deregister");
    close(r);
    close(w);
}

#[test]
fn a_starved_pool_recovers_once_buffers_are_returned() {
    require_completion_tier!();

    // One buffer, so the second inbound message finds the pool empty.
    let sel = Selector::with_ring(1, 64).expect("completion selector");
    let (a, b) = socketpair();
    let token = Token(1);

    sel.register_recv_fd(a, token, Interest::READABLE)
        .expect("register socket");

    write_all(b, b"first");
    let first = collect_completions(&sel, token, Duration::from_secs(2));
    assert_eq!(first.len(), 1, "first message consumes the only buffer");

    // Hold the buffer: the pool is now empty. The next message starves the
    // recv, which ends the multishot registration with -ENOBUFS.
    write_all(b, b"second");
    let mut events = Events::with_capacity(16);
    let deadline = Instant::now() + Duration::from_millis(500);
    while Instant::now() < deadline {
        events.clear();
        sel.poll(&mut events, Some(Duration::from_millis(25)))
            .expect("poll");
        assert!(
            sel.take_completions(token).is_empty(),
            "no buffer is available, so nothing can be delivered"
        );
    }

    assert_eq!(
        sel.starved_tokens(),
        1,
        "the empty pool must have parked this token via -ENOBUFS; if it did not, \
         this test is not exercising the starvation path at all"
    );

    // Release the buffer. The selector must notice and re-arm.
    drop(first);

    let second = collect_completions(&sel, token, Duration::from_secs(3));
    assert_eq!(
        second.len(),
        1,
        "after a buffer is recycled the starved recv must re-arm and deliver"
    );
    match &second[0] {
        Completion::Data(buf) => assert_eq!(&buf[..], b"second"),
        other => panic!("expected Data, got {other:?}"),
    }
    // `second` still holds the only buffer. Kernels before 6.12 try the next
    // recv at once after the last buffer is used, and answer -ENOBUFS even with
    // no data. The token may be parked again here, and that is correct. Return
    // the buffer, then wait for the reactor to re-arm the token.
    drop(second);
    let deadline = Instant::now() + Duration::from_secs(3);
    let mut events = Events::with_capacity(16);
    while sel.starved_tokens() != 0 && Instant::now() < deadline {
        events.clear();
        sel.poll(&mut events, Some(Duration::from_millis(25)))
            .expect("poll");
    }
    assert_eq!(
        sel.starved_tokens(),
        0,
        "the token must no longer be parked once the buffer is returned"
    );

    sel.deregister_fd(a).expect("deregister");
    close(a);
    close(b);
}

#[test]
fn a_buffer_returned_before_the_enobufs_is_seen_still_re_arms() {
    require_completion_tier!();

    // The consumer returns its buffer right after the second message is sent,
    // and before the selector reads any completion. The kernel may already
    // have queued -ENOBUFS for that message. A starved token must still re-arm.
    for round in 0..20_u32 {
        let sel = Selector::with_ring(1, 64).expect("completion selector");
        let (a, b) = socketpair();
        let token = Token(1);
        sel.register_recv_fd(a, token, Interest::READABLE)
            .expect("register socket");

        write_all(b, b"first");
        let first = collect_completions(&sel, token, Duration::from_secs(2));
        assert_eq!(first.len(), 1, "round {round}: first message");

        write_all(b, b"second");
        drop(first);

        let second = collect_completions(&sel, token, Duration::from_secs(3));
        assert_eq!(second.len(), 1, "round {round}: second message must arrive");
        drop(second);

        let deadline = Instant::now() + Duration::from_secs(3);
        let mut events = Events::with_capacity(16);
        while sel.starved_tokens() != 0 && Instant::now() < deadline {
            events.clear();
            sel.poll(&mut events, Some(Duration::from_millis(25)))
                .expect("poll");
        }
        assert_eq!(sel.starved_tokens(), 0, "round {round}: token still parked");

        sel.deregister_fd(a).expect("deregister");
        close(a);
        close(b);
    }
}

/// The evidence for Decision 14 OQ#14.1's committed re-evaluation.
///
/// OQ#14.1 deferred per-worker rings, with a trigger: *"when completion mode
/// lands (14-F4), per-op submissions make SQ contention real — revisit
/// per-worker rings then."* That prediction assumed the completion path submits
/// an SQE per read. Multishot `RECV` does not: one SQE arms an fd for its whole
/// lifetime, and the kernel keeps delivering.
///
/// If this test ever fails — if submissions start growing with reads — the
/// premise of OQ#14.1's deferral has returned and per-worker rings are back on
/// the table.
#[test]
fn submissions_are_per_registration_not_per_read() {
    const MESSAGES: usize = 64;
    require_completion_tier!();

    let sel = Selector::new().expect("completion selector");
    let (a, b) = socketpair();
    let token = Token(1);

    sel.register_recv_fd(a, token, Interest::READABLE)
        .expect("register socket");
    let after_register = sel.submissions();
    assert_eq!(after_register, 1, "arming a socket takes exactly one SQE");

    for i in 0..MESSAGES {
        let msg = format!("message {i}");
        write_all(b, msg.as_bytes());
        let completions = collect_completions(&sel, token, Duration::from_secs(2));
        assert_eq!(completions.len(), 1, "message {i} must be delivered");
        drop(completions);
    }

    let after_reads = sel.submissions();
    assert_eq!(
        after_reads,
        after_register,
        "{MESSAGES} reads pushed {} extra SQE(s). Multishot RECV is supposed to arm \
         once per fd; per-read submission would make the SQ lock a real contention \
         point and would re-open Decision 14 OQ#14.1's per-worker-ring question",
        after_reads - after_register
    );

    sel.deregister_fd(a).expect("deregister");
    close(a);
    close(b);
}

#[test]
fn deregistered_socket_stops_delivering() {
    require_completion_tier!();

    let sel = Selector::new().expect("completion selector");
    let (a, b) = socketpair();
    let token = Token(1);

    sel.register_recv_fd(a, token, Interest::READABLE)
        .expect("register socket");
    sel.deregister_fd(a).expect("deregister");

    write_all(b, b"ignored");
    let completions = collect_completions(&sel, token, Duration::from_millis(300));
    assert!(
        completions.is_empty(),
        "a deregistered socket must deliver nothing, got {completions:?}"
    );

    close(a);
    close(b);
}

/// Plain `register_fd` must never let the kernel eat the caller's bytes.
///
/// WHY: `Poll`/`Registry` users register a socket and then read it themselves —
/// `accept()`, `recv_from()`, `read()`. Completion mode originally armed a
/// multishot `RECV` for every readable socket, so on a completion-mode reactor
/// the kernel drained those sockets into its buffer ring and the caller's own
/// read found nothing. `Poll::new()` selecting this backend inflicted that on
/// every existing user; `tests/poll/mod.rs` caught it (a TCP listener never
/// reported readable, a UDP datagram vanished).
///
/// WHAT: after `register_fd`, the socket still holds its bytes and the caller
/// can read them.
///
/// HOW: completion mode is now opt-in per registration, via `register_recv_fd`.
#[test]
fn plain_registration_leaves_the_bytes_in_the_socket() {
    require_completion_tier!();

    let sel = Selector::new().expect("completion selector");
    let (a, b) = socketpair();
    let token = Token(1);

    sel.register_fd(a, token, Interest::READABLE)
        .expect("register socket");
    assert!(
        !sel.is_recv_token(token),
        "plain register_fd must not arm RECV; completion mode is opt-in"
    );

    write_all(b, b"mine to read");

    // Readiness is reported, exactly as on every other backend.
    let deadline = Instant::now() + Duration::from_secs(2);
    let mut events = Events::with_capacity(16);
    let mut readable = false;
    while Instant::now() < deadline && !readable {
        events.clear();
        sel.poll(&mut events, Some(Duration::from_millis(25)))
            .expect("poll");
        readable = events.iter().any(|e| e.token() == token && e.is_readable());
    }
    assert!(
        readable,
        "a plainly-registered socket must still report readable"
    );

    assert!(
        sel.take_completions(token).is_empty(),
        "no completion inbox for a plainly-registered fd"
    );

    // And the bytes are still ours to read.
    let mut buf = [0u8; 32];
    // SAFETY: reading into a valid local buffer from an owned socket fd.
    let n = unsafe { libc::read(a, buf.as_mut_ptr().cast(), buf.len()) };
    assert!(
        n > 0,
        "the kernel consumed bytes the caller never opted out of: {}",
        io::Error::last_os_error()
    );
    assert_eq!(
        &buf[..usize::try_from(n).expect("Read succeeded")],
        b"mine to read"
    );

    sel.deregister_fd(a).expect("deregister");
    close(a);
    close(b);
}

/// A listening socket cannot `RECV` — there are no bytes, only connections.
#[test]
fn a_listening_socket_falls_back_to_the_poll_path() {
    require_completion_tier!();

    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = listener.local_addr().expect("addr");
    let token = Token(1);

    let sel = Selector::new().expect("completion selector");
    let armed = sel
        .register_recv_fd(
            std::os::fd::AsRawFd::as_raw_fd(&listener),
            token,
            Interest::READABLE,
        )
        .expect("register listener");
    assert!(
        !armed,
        "a listener has no bytes to receive; arming RECV on it would make accept() \
         unreachable"
    );

    let _client = std::net::TcpStream::connect(addr).expect("connect");

    let deadline = Instant::now() + Duration::from_secs(2);
    let mut events = Events::with_capacity(16);
    let mut readable = false;
    while Instant::now() < deadline && !readable {
        events.clear();
        sel.poll(&mut events, Some(Duration::from_millis(25)))
            .expect("poll");
        readable = events.iter().any(|e| e.token() == token && e.is_readable());
    }
    assert!(
        readable,
        "an incoming connection must make the listener readable"
    );
    listener.accept().expect("accept must still work");
}

/// A token that is used again must get only the new socket's bytes (#515).
///
/// WHY: a cancel is asynchronous. The old socket's receive can post a data
/// completion before the cancel lands. The selector used to look the token up
/// from that completion, so it put the old socket's bytes in the new socket's
/// inbox. A late completion without `F_MORE` also re-armed the new socket while
/// its own receive was live. Two receives on one socket split its bytes.
///
/// WHAT: data that the old socket's receive read before the cancel never
/// reaches the new socket's inbox.
///
/// HOW: each receive has its own id. Completions of a cancelled id are stale:
/// the selector returns their buffers to the pool and delivers nothing.
#[test]
fn a_reused_token_gets_only_the_new_sockets_bytes() {
    require_completion_tier!();

    for round in 0..10_u32 {
        let sel = Selector::with_ring(4, 64).expect("completion selector");
        let (a, b) = socketpair();
        let (c, d) = socketpair();
        let token = Token(7);

        sel.register_recv_fd(a, token, Interest::READABLE)
            .expect("register old socket");
        write_all(b, b"old socket");
        // Give the kernel time to post the old receive's data completion. No
        // poll runs, so the completion waits in the queue past the cancel.
        std::thread::sleep(Duration::from_millis(20));
        sel.deregister_fd(a).expect("deregister old socket");

        sel.register_recv_fd(c, token, Interest::READABLE)
            .expect("register new socket");
        write_all(d, b"new socket");

        let mut got = Vec::new();
        let deadline = Instant::now() + Duration::from_millis(500);
        let mut events = Events::with_capacity(16);
        while Instant::now() < deadline {
            events.clear();
            sel.poll(&mut events, Some(Duration::from_millis(25)))
                .expect("poll");
            for completion in sel.take_completions(token) {
                match completion {
                    Completion::Data(buf) => got.extend_from_slice(&buf[..]),
                    other => panic!("round {round}: unexpected {other:?}"),
                }
            }
        }
        assert_eq!(
            String::from_utf8_lossy(&got),
            "new socket",
            "round {round}: the reused token must carry only the new socket's bytes"
        );
        assert!(
            sel.bufring().has_free_buffer(),
            "round {round}: stale completions must return their buffers to the pool"
        );

        sel.deregister_fd(c).expect("deregister new socket");
        for fd in [a, b, c, d] {
            close(fd);
        }
    }
}
