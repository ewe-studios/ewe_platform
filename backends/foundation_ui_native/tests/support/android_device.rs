//! Mock helper binary and TCP relay support for Android device host tests.

pub(crate) mod mock_helper {

use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::OnceLock,
};

const HELPER_SOURCE: &str = r#"
use std::{
    env, fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process, thread,
    time::Duration,
};

fn read_frame(input: &mut impl Read, limit: usize) -> Option<Vec<u8>> {
    let mut header = [0u8; 4];
    if input.read_exact(&mut header).is_err() {
        return None;
    }
    let size = u32::from_be_bytes(header) as usize;
    if size == 0 || size > limit {
        return None;
    }
    let mut payload = vec![0u8; size];
    if input.read_exact(&mut payload).is_err() {
        return None;
    }
    Some(payload)
}

fn write_frame(output: &mut impl Write, payload: &[u8]) {
    let size = u32::try_from(payload.len()).expect("frame size fits u32");
    output.write_all(&size.to_be_bytes()).unwrap();
    output.write_all(payload).unwrap();
    output.flush().unwrap();
}

fn decode_fields(payload: &[u8]) -> (u8, Vec<String>) {
    let op = payload[0];
    let mut index = 1usize;
    let mut fields = Vec::new();
    while index < payload.len() {
        let len_bytes: [u8; 4] = payload[index..index + 4].try_into().unwrap();
        let len = u32::from_be_bytes(len_bytes) as usize;
        index += 4;
        let value = std::str::from_utf8(&payload[index..index + len])
            .unwrap()
            .to_owned();
        index += len;
        fields.push(value);
    }
    (op, fields)
}

fn remote_path(store: &Path, remote: &str) -> PathBuf {
    let safe: String = remote
        .chars()
        .map(|ch| if matches!(ch, '/' | '\\' | ':') { '_' } else { ch })
        .collect();
    store.join(safe)
}

fn copy_bounded(
    src: &mut impl Read,
    dst: &mut impl Write,
    chunk_limit: usize,
    delay: Duration,
) -> io::Result<()> {
    let mut buffer = vec![0u8; chunk_limit.max(1)];
    loop {
        let read = src.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        dst.write_all(&buffer[..read])?;
        if !delay.is_zero() {
            dst.flush()?;
            thread::sleep(delay);
        }
    }
    dst.flush()?;
    Ok(())
}

fn reply_ok(output: &mut impl Write, body: &[u8]) {
    let mut frame = Vec::with_capacity(1 + body.len());
    frame.push(0);
    frame.extend_from_slice(body);
    write_frame(output, &frame);
}

fn reply_err(output: &mut impl Write, status: u8, message: &str) {
    let mut frame = Vec::with_capacity(1 + message.len());
    frame.push(status);
    frame.extend_from_slice(message.as_bytes());
    write_frame(output, &frame);
}

fn stream_bytes() -> Vec<u8> {
    (0..4096usize)
        .map(|offset| ((offset * 67) ^ (offset >> 8)).to_le_bytes()[0])
        .collect()
}

fn handle_shell_next(
    output: &mut impl Write,
    command: &str,
    step: &mut usize,
    open_summary: &str,
    limit: usize,
    broken: &mut bool,
) {
    let current = *step;
    *step += 1;
    match command {
        "echo-open" => match current {
            0 => {
                let mut body = vec![1];
                body.extend_from_slice(open_summary.as_bytes());
                reply_ok(output, &body);
            }
            _ => reply_ok(output, &[3, 0]),
        },
        "split-streams" => match current {
            0 => reply_ok(output, b"\x01out"),
            1 => reply_ok(output, b"\x02err"),
            _ => reply_ok(output, &[3, 7]),
        },
        "block" => match current {
            0 => reply_ok(output, b"\x01ready"),
            _ => {
                thread::sleep(Duration::from_secs(60));
                reply_ok(output, &[3, 0]);
            }
        },
        "exit-mid-shell" => match current {
            0 => reply_ok(output, b"\x01partial"),
            _ => process::exit(42),
        },
        "malformed-shell-kind" => reply_ok(output, &[9, 1, 2, 3]),
        "malformed-shell-exit" => reply_ok(output, &[3, 1, 2]),
        "malformed-unknown-status" => write_frame(output, &[99]),
        "malformed-invalid-utf8" => write_frame(output, &[1, 0xff, 0xfe, 0x80]),
        "connection-drop" => match current {
            0 => reply_ok(output, b"\x01ready"),
            _ => {
                *broken = true;
                reply_err(output, 1, "Simulated socket closed");
            }
        },
        "stream-many" => {
            let payload = stream_bytes();
            let chunk = limit.saturating_sub(2).max(1);
            let start = current.saturating_mul(chunk);
            if start < payload.len() {
                let end = (start + chunk).min(payload.len());
                let mut body = Vec::with_capacity(1 + (end - start));
                body.push(1);
                body.extend_from_slice(&payload[start..end]);
                reply_ok(output, &body);
            } else {
                reply_ok(output, &[3, 0]);
            }
        }
        _ => reply_err(output, 2, "Unknown mock shell command"),
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    assert_eq!(args.get(1).map(String::as_str), Some("-jar"));
    let scenario_path = PathBuf::from(&args[2]);
    let limit: usize = args[3].parse().unwrap();

    let scenario = fs::read_to_string(&scenario_path).unwrap();
    let mut lines = scenario.lines();
    let mode = lines.next().unwrap_or("normal");
    let store = lines.next().map(PathBuf::from);

    let mut stdin = io::stdin().lock();
    let mut stdout = io::stdout().lock();

    if mode == "exit-on-open" {
        process::exit(9);
    }

    let Some(first) = read_frame(&mut stdin, limit) else {
        return;
    };

    match mode {
        "stall-on-open" => {
            thread::sleep(Duration::from_secs(30));
            return;
        }
        "malformed-zero-frame" => {
            stdout.write_all(&[0, 0, 0, 0]).unwrap();
            stdout.flush().unwrap();
            return;
        }
        "malformed-oversize-frame" => {
            let too_big = u32::try_from(limit + 1).unwrap();
            stdout.write_all(&too_big.to_be_bytes()).unwrap();
            stdout.flush().unwrap();
            return;
        }
        "malformed-unknown-status" => {
            write_frame(&mut stdout, &[99]);
            return;
        }
        "malformed-invalid-utf8" => {
            write_frame(&mut stdout, &[1, 0xff, 0xfe, 0x80]);
            return;
        }
        _ => {}
    }

    let mut open_summary = String::new();
    let mut active_shell: Option<(String, usize)> = None;
    let mut broken = false;

    let mut pending = Some(first);
    while let Some(frame) = pending.take().or_else(|| read_frame(&mut stdin, limit)) {
        let (op, fields) = decode_fields(&frame);
        match op {
            1 => {
                let transport = &fields[0];
                let host = &fields[1];
                let port = &fields[2];
                let serial = &fields[3];
                let timeout = &fields[4];
                if serial == "invalid-device!" {
                    reply_err(&mut stdout, 2, "Invalid device serial");
                } else if serial == "missing-device" {
                    reply_err(&mut stdout, 1, "Device not found");
                } else if transport == "direct" && serial == "wrong-serial" {
                    reply_err(
                        &mut stdout,
                        2,
                        "The direct endpoint has a different device serial",
                    );
                } else {
                    open_summary = format!("{transport}|{host}|{port}|{serial}|{timeout}");
                    reply_ok(&mut stdout, &[]);
                }
            }
            2 => {
                if broken {
                    reply_err(&mut stdout, 1, "Connection already closed");
                } else {
                    active_shell = Some((fields[0].clone(), 0));
                    reply_ok(&mut stdout, &[]);
                }
            }
            3 => {
                if let Some((ref cmd, ref mut step)) = active_shell {
                    handle_shell_next(
                        &mut stdout,
                        cmd,
                        step,
                        &open_summary,
                        limit,
                        &mut broken,
                    );
                } else {
                    reply_err(&mut stdout, 2, "No active shell");
                }
            }
            4 => {
                active_shell = None;
                reply_ok(&mut stdout, &[]);
            }
            5 => {
                let store_dir = store.as_ref().expect("store directory");
                fs::create_dir_all(store_dir).unwrap();
                let local = PathBuf::from(&fields[0]);
                let remote = &fields[1];
                let staging_id = &fields[2];
                let staged = store_dir.join(format!(".tmp-{staging_id}"));
                let target = remote_path(store_dir, remote);
                let chunk_cap = limit.min(512);
                let delay = if remote.ends_with(".slow") {
                    Duration::from_millis(2)
                } else {
                    Duration::ZERO
                };
                let mut src = fs::File::open(&local).unwrap();
                let mut dst = fs::File::create(&staged).unwrap();
                copy_bounded(&mut src, &mut dst, chunk_cap, delay).unwrap();
                drop(dst);
                fs::rename(&staged, &target).unwrap();
                reply_ok(&mut stdout, &[]);
            }
            6 => {
                let store_dir = store.as_ref().expect("store directory");
                let local = PathBuf::from(&fields[0]);
                let remote = &fields[1];
                let target = remote_path(store_dir, remote);
                if !target.exists() {
                    reply_err(&mut stdout, 2, "Remote file not found");
                    continue;
                }
                let temp = local
                    .parent()
                    .unwrap_or_else(|| Path::new("."))
                    .join(".mock-download.tmp");
                let chunk_cap = limit.min(512);
                let delay = if remote.ends_with(".slow") {
                    Duration::from_millis(2)
                } else {
                    Duration::ZERO
                };
                let mut src = fs::File::open(&target).unwrap();
                let mut dst = fs::File::create(&temp).unwrap();
                copy_bounded(&mut src, &mut dst, chunk_cap, delay).unwrap();
                drop(dst);
                fs::rename(&temp, &local).unwrap();
                reply_ok(&mut stdout, &[]);
            }
            _ => reply_err(&mut stdout, 2, "Unsupported mock operation"),
        }
    }
}
"#;

pub(crate) struct MockScenario {
    _dir: tempfile::TempDir,
    pub(crate) binary: PathBuf,
    pub(crate) scenario_file: PathBuf,
    pub(crate) store_dir: PathBuf,
}

impl MockScenario {
    pub(crate) fn new(mode: &str) -> Self {
        let dir = tempfile::tempdir().expect("create mock scenario directory");
        let scenario_file = dir.path().join("scenario.txt");
        let store_dir = dir.path().join("store");
        fs::write(&scenario_file, format!("{mode}\n{}\n", store_dir.display()))
            .expect("write mock scenario file");
        Self {
            _dir: dir,
            binary: compiled_helper().to_path_buf(),
            scenario_file,
            store_dir,
        }
    }
}

fn compiled_helper() -> &'static Path {
    static BINARY: OnceLock<(tempfile::TempDir, PathBuf)> = OnceLock::new();
    let (_, path) = BINARY.get_or_init(|| {
        let root = option_env!("CARGO_TARGET_TMPDIR")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir);
        fs::create_dir_all(&root).expect("create target tmpdir");
        let dir = tempfile::Builder::new()
            .prefix("ewe-android-mock-helper-")
            .tempdir_in(&root)
            .expect("create mock helper build directory");
        let source = dir.path().join("mock_helper.rs");
        let binary = dir
            .path()
            .join(format!("mock_helper{}", std::env::consts::EXE_SUFFIX));
        fs::write(&source, HELPER_SOURCE).expect("write mock helper source");
        let rustc = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
        let status = Command::new(rustc)
            .arg("--edition=2021")
            .arg(&source)
            .arg("-O")
            .arg("-o")
            .arg(&binary)
            .status()
            .expect("invoke rustc for mock helper");
        assert!(status.success(), "mock helper failed to compile");
        (dir, binary)
    });
    path.as_path()
}
}

pub(crate) mod relay {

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

pub(crate) struct Relay {
    pub(crate) address: SocketAddr,
    stopped: Arc<AtomicBool>,
    sockets: Arc<Mutex<Vec<TcpStream>>>,
    accept: Option<thread::JoinHandle<()>>,
}

impl Relay {
    pub(crate) fn start() -> Self {
        Self::start_with_throttle(None)
    }

    pub(crate) fn start_throttled(chunk_bytes: usize, delay: Duration) -> Self {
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

    pub(crate) fn cut(&mut self) {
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
}
