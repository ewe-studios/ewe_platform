use std::{
    fs::OpenOptions,
    io::{self, Read, Write},
    os::fd::AsRawFd,
    os::unix::fs::OpenOptionsExt,
    sync::{mpsc, Arc},
    task::{Wake, Waker},
    time::Duration,
};

use foundation_reactor::FdReadiness;

struct ReadEvent(mpsc::SyncSender<()>);

impl Wake for ReadEvent {
    fn wake(self: Arc<Self>) {
        match self.0.try_send(()) {
            Ok(()) | Err(mpsc::TrySendError::Full(()) | mpsc::TrySendError::Disconnected(())) => {}
        }
    }
}

#[test]
fn finds_readable_pipe_after_its_only_edge_is_cleared() {
    let (read_end, mut writer) = io::pipe().expect("open a pipe");
    let mut reader = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NONBLOCK)
        .open(format!("/proc/self/fd/{}", read_end.as_raw_fd()))
        .expect("open the read end in nonblocking mode");
    drop(read_end);
    let readiness = FdReadiness::register(reader.as_raw_fd()).expect("register the read end");
    assert!(!readiness.poll_ready());

    let (wake, event) = mpsc::sync_channel(1);
    let waker = Waker::from(Arc::new(ReadEvent(wake)));
    assert!(readiness.register_waker(&waker));
    writer.write_all(b"x").expect("write one byte");
    event
        .recv_timeout(Duration::from_secs(3))
        .expect("the original edge arrives");
    assert!(readiness.ready().is_readable());

    readiness.clear();
    assert!(
        !readiness.ready().is_readable(),
        "the recorded edge is gone"
    );
    assert!(
        readiness.poll_ready(),
        "the direct check finds the unread byte"
    );

    let mut byte = [0];
    reader.read_exact(&mut byte).expect("read the byte");
    assert_eq!(&byte, b"x");
    assert!(!readiness.poll_ready(), "the empty pipe is pending");
}
