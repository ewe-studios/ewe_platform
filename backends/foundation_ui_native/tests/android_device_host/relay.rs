//! Cut the test session's connections without stopping the shared server.

use std::{
    io::{self, Read as _, Write as _},
    net::{Shutdown, SocketAddr, TcpListener, TcpStream},
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc, Mutex,
    },
    thread,
    time::Duration,
};

pub(super) struct Relay {
    pub(super) address: SocketAddr,
    stopped: Arc<AtomicBool>,
    sockets: Arc<Mutex<Vec<TcpStream>>>,
    accept: Option<thread::JoinHandle<()>>,
}

impl Relay {
    pub(super) fn start() -> Self {
        Self::start_with_throttle(None)
    }

    pub(super) fn start_throttled(chunk_bytes: usize, delay: Duration) -> Self {
        Self::start_with_throttle(Some((chunk_bytes.max(1), delay)))
    }

    fn start_with_throttle(throttle: Option<(usize, Duration)>) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let stopped = Arc::new(AtomicBool::new(false));
        let sockets = Arc::new(Mutex::new(Vec::new()));
        let keep_stopped = stopped.clone();
        let keep_sockets = sockets.clone();
        let accept = thread::spawn(move || {
            for incoming in listener.incoming() {
                let mut incoming = incoming.unwrap();
                let mut sockets = keep_sockets.lock().unwrap();
                if keep_stopped.load(Ordering::Acquire) {
                    break;
                }
                let mut upstream = TcpStream::connect("127.0.0.1:5037").unwrap();
                let mut request = incoming.try_clone().unwrap();
                let mut forward = upstream.try_clone().unwrap();
                sockets.extend([incoming.try_clone().unwrap(), upstream.try_clone().unwrap()]);
                drop(sockets);
                thread::spawn(move || {
                    thread::scope(|scope| {
                        scope.spawn(|| {
                            if let Some((chunk_bytes, delay)) = throttle {
                                let mut buffer = vec![0u8; chunk_bytes];
                                while let Ok(read) = request.read(&mut buffer) {
                                    if read == 0 || forward.write_all(&buffer[..read]).is_err() {
                                        break;
                                    }
                                    let _ = forward.flush();
                                    thread::sleep(delay);
                                }
                            } else {
                                let _ = io::copy(&mut request, &mut forward);
                            }
                            let _ = forward.shutdown(Shutdown::Write);
                        });
                        let _ = io::copy(&mut upstream, &mut incoming);
                        let _ = incoming.shutdown(Shutdown::Both);
                    });
                });
            }
        });
        Self {
            address,
            stopped,
            sockets,
            accept: Some(accept),
        }
    }

    pub(super) fn cut(&mut self) {
        if let Some(accept) = self.accept.take() {
            self.stopped.store(true, Ordering::Release);
            for socket in self.sockets.lock().unwrap().drain(..) {
                let _ = socket.shutdown(Shutdown::Both);
            }
            let _ = TcpStream::connect(self.address);
            accept.join().unwrap();
        }
    }
}

impl Drop for Relay {
    fn drop(&mut self) {
        self.cut();
    }
}
