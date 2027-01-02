//! Tests for [`SunsetBackend`] covering configuration, clock injection, key loading,
//! host key policies, transport errors, and loopback Secure Shell (SSH) 2.0 round-trips.

#![cfg(feature = "sunset")]

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use base64::Engine as _;
use foundation_context::{Ctx, MinimumElement};
use foundation_core::valtron::SimulatedClock;
use foundation_sshkit::{
    Backend, Command, Host, HostKeyChecking, SshKitError, SunsetBackend, SunsetBackendConfig,
};
use hmac::{Hmac, KeyInit as _, Mac as _};
use sha1::Sha1;
use sunset::{ChanData, ChanHandle, Event, KeyType, Runner, ServEvent, SignKey};

/// Action executed by the loopback SSH server when a client sends an `exec` request.
enum LoopbackAction {
    /// Reply with fixed standard output and standard error bytes.
    Reply { stdout: Vec<u8>, stderr: Vec<u8> },
    /// Read `expected_len` bytes from channel input and record them.
    ReceiveUpload {
        expected_len: usize,
        received: Arc<Mutex<Vec<u8>>>,
    },
    /// Drop the TCP connection immediately after accepting `exec`.
    DropAbruptly,
}

/// Flush all queued server packets to the Transmission Control Protocol (TCP) stream.
fn flush_server(runner: &mut Runner<'static, sunset::Server>, stream: &mut TcpStream) {
    while runner.is_output_pending() {
        let out = runner.output_buf();
        if out.is_empty() {
            break;
        }
        let Ok(n) = stream.write(out) else {
            break;
        };
        if n == 0 {
            break;
        }
        runner.consume_output(n);
    }
    let _ = stream.flush();
}

/// Advance the loopback server runner until it yields `Event::None` or closes.
fn step_server_events(
    runner: &mut Runner<'static, sunset::Server>,
    host_key: &SignKey,
    expected_user: &str,
    expected_password: &str,
    recorded_command: &Arc<Mutex<Option<String>>>,
    chan: &mut Option<ChanHandle>,
    exec_started: &mut bool,
) -> Result<bool, ()> {
    loop {
        match runner.progress() {
            Ok(Event::Serv(ServEvent::Hostkeys(hk))) => {
                if hk.hostkeys(&[host_key]).is_err() {
                    return Err(());
                }
            }
            Ok(Event::Serv(ServEvent::FirstAuth(auth))) => {
                let _ = auth.reject();
            }
            Ok(Event::Serv(ServEvent::PasswordAuth(auth))) => {
                if auth.matches_username(expected_user)
                    && auth.matches_password(expected_password)
                {
                    let _ = auth.allow();
                } else {
                    let _ = auth.reject();
                }
            }
            Ok(Event::Serv(ServEvent::PubkeyAuth(auth))) => {
                let _ = auth.reject();
            }
            Ok(Event::Serv(ServEvent::OpenSession(open))) => {
                if let Ok(ch) = open.accept() {
                    *chan = Some(ch);
                }
            }
            Ok(Event::Serv(ServEvent::SessionExec(exec))) => {
                if let Ok(cmd) = exec.command() {
                    *recorded_command.lock().expect("cmd lock") = Some(cmd.to_string());
                }
                if exec.succeed().is_err() {
                    return Err(());
                }
                *exec_started = true;
            }
            Ok(Event::Serv(ServEvent::Defunct)) => return Ok(true),
            Ok(
                Event::Serv(ServEvent::Authenticated | ServEvent::PollAgain) | Event::Progressed,
            ) => {}
            Ok(Event::None) => return Ok(false),
            Ok(_) | Err(_) => return Err(()),
        }
    }
}

/// Gracefully close the server write side and drain remaining client bytes.
fn graceful_close_server(stream: &mut TcpStream, net_buf: &mut [u8]) {
    let _ = stream.shutdown(std::net::Shutdown::Write);
    while let Ok(n) = stream.read(net_buf) {
        if n == 0 {
            break;
        }
    }
}

/// Pump one iteration of the loopback server action after `exec` starts.
///
/// Returns `(done, wrote_any)`.
#[allow(clippy::too_many_arguments)]
fn pump_server_action(
    runner: &mut Runner<'static, sunset::Server>,
    stream: &mut TcpStream,
    ch: &ChanHandle,
    action: &LoopbackAction,
    net_buf: &mut [u8],
    chan_buf: &mut [u8],
    out_off: &mut usize,
    err_off: &mut usize,
    upload_bytes_read: &mut usize,
) -> (bool, bool) {
    match action {
        LoopbackAction::Reply { stdout, stderr } => {
            let mut wrote_any = false;
            while *out_off < stdout.len() {
                flush_server(runner, stream);
                match runner.write_channel(ch, ChanData::Normal, &stdout[*out_off..]) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        *out_off += n;
                        wrote_any = true;
                    }
                }
            }
            if *out_off == stdout.len() {
                while *err_off < stderr.len() {
                    flush_server(runner, stream);
                    match runner.write_channel(ch, ChanData::Stderr, &stderr[*err_off..]) {
                        Ok(0) | Err(_) => break,
                        Ok(n) => {
                            *err_off += n;
                            wrote_any = true;
                        }
                    }
                }
            }
            flush_server(runner, stream);
            if *out_off == stdout.len() && *err_off == stderr.len() {
                graceful_close_server(stream, net_buf);
                return (true, wrote_any);
            }
            (false, wrote_any)
        }
        LoopbackAction::ReceiveUpload {
            expected_len,
            received,
        } => {
            while let Some((num, _dt, _len)) = runner.read_channel_ready() {
                if num != ch.num() {
                    break;
                }
                match runner.read_channel_either(ch, chan_buf) {
                    Ok((n, _)) if n > 0 => {
                        received
                            .lock()
                            .expect("received lock")
                            .extend_from_slice(&chan_buf[..n]);
                        *upload_bytes_read += n;
                    }
                    _ => break,
                }
            }
            flush_server(runner, stream);
            if *upload_bytes_read >= *expected_len {
                graceful_close_server(stream, net_buf);
                return (true, false);
            }
            (false, false)
        }
        LoopbackAction::DropAbruptly => (true, false),
    }
}

/// Spawn an in-process `sunset` SSH 2.0 server on `127.0.0.1:0` that accepts one connection.
fn spawn_loopback_server(
    host_key: SignKey,
    expected_user: &'static str,
    expected_password: &'static str,
    recorded_command: Arc<Mutex<Option<String>>>,
    action: LoopbackAction,
) -> (u16, thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback listener");
    let port = listener.local_addr().expect("local addr").port();

    let handle = thread::spawn(move || {
        let Ok((mut stream, _)) = listener.accept() else {
            return;
        };
        let _ = stream.set_read_timeout(Some(Duration::from_secs(5)));
        let _ = stream.set_write_timeout(Some(Duration::from_secs(5)));
        let _ = stream.set_nodelay(true);

        let mut runner = Runner::new_server_owned();
        let mut net_buf = vec![0u8; 32 * 1024];
        let mut net_pos = 0usize;
        let mut net_len = 0usize;
        let mut chan_buf = vec![0u8; 32 * 1024];
        let mut chan: Option<ChanHandle> = None;
        let mut exec_started = false;
        let mut out_off = 0usize;
        let mut err_off = 0usize;
        let mut upload_bytes_read = 0usize;

        loop {
            flush_server(&mut runner, &mut stream);

            if net_pos < net_len && runner.is_input_ready() {
                match runner.input(&net_buf[net_pos..net_len]) {
                    Ok(consumed) => net_pos += consumed,
                    Err(_) => break,
                }
            }

            let Ok(defunct) = step_server_events(
                &mut runner,
                &host_key,
                expected_user,
                expected_password,
                &recorded_command,
                &mut chan,
                &mut exec_started,
            ) else {
                return;
            };

            if exec_started {
                if let Some(ref ch) = chan {
                    let (done, wrote_any) = pump_server_action(
                        &mut runner,
                        &mut stream,
                        ch,
                        &action,
                        &mut net_buf,
                        &mut chan_buf,
                        &mut out_off,
                        &mut err_off,
                        &mut upload_bytes_read,
                    );
                    if done {
                        break;
                    }
                    if wrote_any {
                        continue;
                    }
                }
            }

            flush_server(&mut runner, &mut stream);

            if defunct {
                break;
            }

            if net_pos < net_len && runner.is_input_ready() {
                continue;
            }

            if runner.is_input_ready() {
                match stream.read(&mut net_buf) {
                    Ok(0) => runner.close_input(),
                    Ok(n) => {
                        net_pos = 0;
                        net_len = n;
                    }
                    Err(_) => break,
                }
            } else {
                break;
            }
        }
    });

    (port, handle)
}

#[test]
fn config_defaults_and_builders() {
    let default_cfg = SunsetBackendConfig::default();
    assert_eq!(default_cfg.connect_timeout, Duration::from_secs(30));
    assert_eq!(default_cfg.io_timeout, Duration::from_secs(60));
    assert_eq!(default_cfg.chunk_size, 32 * 1024);
    assert_eq!(default_cfg.max_output_bytes, 16 * 1024 * 1024);
    assert_eq!(default_cfg.host_key_checking, HostKeyChecking::AcceptNew);
    assert_eq!(default_cfg.known_hosts_file, None);

    let custom_cfg = SunsetBackendConfig::new()
        .with_connect_timeout(Duration::from_secs(10))
        .with_io_timeout(Duration::from_secs(20))
        .with_chunk_size(0)
        .with_max_output_bytes(4096)
        .with_host_key_checking(HostKeyChecking::Yes)
        .with_known_hosts_file("/tmp/custom_known_hosts");

    assert_eq!(custom_cfg.connect_timeout, Duration::from_secs(10));
    assert_eq!(custom_cfg.io_timeout, Duration::from_secs(20));
    assert_eq!(custom_cfg.chunk_size, 1);
    assert_eq!(custom_cfg.max_output_bytes, 4096);
    assert_eq!(custom_cfg.host_key_checking, HostKeyChecking::Yes);
    assert_eq!(
        custom_cfg.known_hosts_file,
        Some(PathBuf::from("/tmp/custom_known_hosts"))
    );
}

#[test]
fn from_ctx_requires_injected_clock() {
    let clock = Arc::new(SimulatedClock::new(Duration::ZERO));
    let empty_ctx = Ctx::incomplete_for_test(clock.clone(), MinimumElement::Clock);
    let err = SunsetBackend::from_ctx(&empty_ctx)
        .err()
        .expect("missing clock must fail");
    assert!(matches!(err.current_context(), SshKitError::MissingClock));

    let ctx_with_clock = Ctx::fixed(clock);
    let backend = SunsetBackend::from_ctx(&ctx_with_clock).expect("backend with clock");
    assert_eq!(
        backend.config().host_key_checking,
        HostKeyChecking::AcceptNew
    );
}

#[test]
fn key_loading_reports_missing_and_invalid_key_files() {
    let temp = tempfile::tempdir().expect("temp dir");
    let missing_path = temp.path().join("does_not_exist");
    let err = SunsetBackend::load_key_file(&missing_path).expect_err("missing key file must fail");
    assert!(matches!(err.current_context(), SshKitError::Operation(_)));

    let invalid_path = temp.path().join("bad_key");
    std::fs::write(&invalid_path, b"not an openssh key").expect("write invalid key");
    let err = SunsetBackend::load_key_file(&invalid_path).expect_err("invalid key file must fail");
    assert!(matches!(err.current_context(), SshKitError::Operation(_)));
}

#[test]
fn host_key_policies_enforce_accept_new_yes_no_and_mismatch() {
    let temp = tempfile::tempdir().expect("temp dir");
    let kh_path = temp.path().join("known_hosts");
    let clock = Arc::new(SimulatedClock::new(Duration::ZERO));
    let host = Host::parse("deploy@127.0.0.1:2222");

    let key_a = SignKey::generate(KeyType::Ed25519, None).expect("generate key A");
    let key_b = SignKey::generate(KeyType::Ed25519, None).expect("generate key B");

    // HostKeyChecking::No accepts without creating known_hosts.
    let no_backend = SunsetBackend::new(
        SunsetBackendConfig::new()
            .with_host_key_checking(HostKeyChecking::No)
            .with_known_hosts_file(&kh_path),
        clock.clone(),
    );
    no_backend
        .verify_host_key(&host, &key_a.pubkey())
        .expect("No policy accepts any key");
    assert!(!kh_path.exists());

    // HostKeyChecking::Yes rejects an unknown host.
    let yes_backend = SunsetBackend::new(
        SunsetBackendConfig::new()
            .with_host_key_checking(HostKeyChecking::Yes)
            .with_known_hosts_file(&kh_path),
        clock.clone(),
    );
    let err = yes_backend
        .verify_host_key(&host, &key_a.pubkey())
        .expect_err("Yes policy must reject unknown host");
    assert!(matches!(err.current_context(), SshKitError::HostKey(_)));

    // HostKeyChecking::AcceptNew records the new host key on first use.
    let tofu_backend = SunsetBackend::new(
        SunsetBackendConfig::new()
            .with_host_key_checking(HostKeyChecking::AcceptNew)
            .with_known_hosts_file(&kh_path),
        clock,
    );
    tofu_backend
        .verify_host_key(&host, &key_a.pubkey())
        .expect("AcceptNew trusts new host key");
    let stored = std::fs::read_to_string(&kh_path).expect("read known_hosts");
    assert!(stored.contains("[127.0.0.1]:2222 ssh-ed25519 "));

    // Both Yes and AcceptNew accept the recorded key.
    yes_backend
        .verify_host_key(&host, &key_a.pubkey())
        .expect("Yes policy accepts matching key");
    tofu_backend
        .verify_host_key(&host, &key_a.pubkey())
        .expect("AcceptNew accepts matching key");

    // Both Yes and AcceptNew reject a changed key.
    let mismatch_yes = yes_backend
        .verify_host_key(&host, &key_b.pubkey())
        .expect_err("Yes policy rejects changed key");
    assert!(matches!(
        mismatch_yes.current_context(),
        SshKitError::HostKey(_)
    ));

    let mismatch_tofu = tofu_backend
        .verify_host_key(&host, &key_b.pubkey())
        .expect_err("AcceptNew rejects changed key");
    assert!(matches!(
        mismatch_tofu.current_context(),
        SshKitError::HostKey(_)
    ));
}

#[test]
fn execute_reports_transport_error_on_closed_port() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind ephemeral port");
    let closed_port = listener.local_addr().expect("local addr").port();
    drop(listener);

    let clock = Arc::new(SimulatedClock::new(Duration::ZERO));
    let backend = SunsetBackend::new(
        SunsetBackendConfig::new()
            .with_connect_timeout(Duration::from_secs(2))
            .with_host_key_checking(HostKeyChecking::No),
        clock,
    );
    let host = Host::parse(&format!("deploy@127.0.0.1:{closed_port}")).with_password("s3cret");
    let err = backend
        .execute(&host, &Command::new("echo").arg("hi"))
        .expect_err("closed port must fail");
    assert!(matches!(err.current_context(), SshKitError::Operation(_)));
}

#[test]
fn loopback_exec_handshake_auth_and_output_roundtrip() {
    let temp = tempfile::tempdir().expect("temp dir");
    let kh_path = temp.path().join("known_hosts");
    let server_key = SignKey::generate(KeyType::Ed25519, None).expect("generate server key");
    let recorded_cmd = Arc::new(Mutex::new(None));

    let (port, server_thread) = spawn_loopback_server(
        server_key.clone(),
        "deploy",
        "s3cret",
        recorded_cmd.clone(),
        LoopbackAction::Reply {
            stdout: b"hello from sunset\n".to_vec(),
            stderr: b"warn line\n".to_vec(),
        },
    );

    let clock = Arc::new(SimulatedClock::new(Duration::ZERO));
    let backend = SunsetBackend::new(
        SunsetBackendConfig::new()
            .with_connect_timeout(Duration::from_secs(5))
            .with_io_timeout(Duration::from_secs(5))
            .with_host_key_checking(HostKeyChecking::AcceptNew)
            .with_known_hosts_file(&kh_path),
        clock,
    );

    let host = Host::parse(&format!("deploy@127.0.0.1:{port}")).with_password("s3cret");
    // `sunset::Server` 0.6 does not implement sending `exit-status`, so the session
    // completes handshake, auth, exec, and data exchange, then closes without an exit code.
    let err = backend
        .execute(&host, &Command::new("uname").arg("-s"))
        .expect_err("closing without exit-status must return an error");

    server_thread.join().expect("server thread finishes");

    assert!(matches!(err.current_context(), SshKitError::Operation(_)));
    assert!(
        format!("{err}").contains("ssh session closed without exit status"),
        "unexpected error: {err}"
    );
    assert_eq!(
        recorded_cmd.lock().expect("cmd lock").as_deref(),
        Some("uname -s")
    );

    // Verify TOFU wrote the server host key.
    let stored = std::fs::read_to_string(&kh_path).expect("read known_hosts");
    assert!(stored.contains(&format!("[127.0.0.1]:{port} ssh-ed25519 ")));
}

#[test]
fn abrupt_disconnect_without_exit_status_returns_error() {
    let server_key = SignKey::generate(KeyType::Ed25519, None).expect("generate server key");
    let recorded_cmd = Arc::new(Mutex::new(None));

    let (port, server_thread) = spawn_loopback_server(
        server_key,
        "deploy",
        "s3cret",
        recorded_cmd,
        LoopbackAction::DropAbruptly,
    );

    let clock = Arc::new(SimulatedClock::new(Duration::ZERO));
    let backend = SunsetBackend::new(
        SunsetBackendConfig::new()
            .with_connect_timeout(Duration::from_secs(5))
            .with_io_timeout(Duration::from_secs(5))
            .with_host_key_checking(HostKeyChecking::No),
        clock,
    );

    let host = Host::parse(&format!("deploy@127.0.0.1:{port}")).with_password("s3cret");
    let err = backend
        .execute(&host, &Command::new("echo").arg("hi"))
        .expect_err("abrupt disconnect must return an error");

    server_thread.join().expect("server thread finishes");

    assert!(matches!(err.current_context(), SshKitError::Operation(_)));
    assert!(
        format!("{err}").contains("ssh session closed without exit status"),
        "unexpected error: {err}"
    );
}

#[test]
fn loopback_download_and_upload_stream_in_bounded_chunks() {
    let temp = tempfile::tempdir().expect("temp dir");
    let payload: Vec<u8> = (0u8..=255).cycle().take(70_000).collect();

    // 1) Download test with small 4 KiB chunks.
    let download_key = SignKey::generate(KeyType::Ed25519, None).expect("server key");
    let download_cmd = Arc::new(Mutex::new(None));
    let (dl_port, dl_server) = spawn_loopback_server(
        download_key,
        "deploy",
        "s3cret",
        download_cmd.clone(),
        LoopbackAction::Reply {
            stdout: payload.clone(),
            stderr: Vec::new(),
        },
    );

    let clock = Arc::new(SimulatedClock::new(Duration::ZERO));
    let backend = SunsetBackend::new(
        SunsetBackendConfig::new()
            .with_chunk_size(4096)
            .with_host_key_checking(HostKeyChecking::No),
        clock,
    );

    let dl_host = Host::parse(&format!("deploy@127.0.0.1:{dl_port}")).with_password("s3cret");
    let local_download = temp.path().join("downloaded.bin");
    let dl_err = backend
        .download(
            &dl_host,
            PathBuf::from("/remote/data.bin").as_path(),
            &local_download,
        )
        .expect_err("sunset loopback server omits exit-status");
    dl_server.join().expect("download server finishes");

    assert!(format!("{dl_err}").contains("ssh session closed without exit status"));
    assert_eq!(
        std::fs::read(&local_download).expect("read downloaded file"),
        payload
    );
    assert_eq!(
        download_cmd.lock().expect("cmd lock").as_deref(),
        Some("cat '/remote/data.bin'")
    );

    // 2) Upload test with small 4 KiB chunks.
    let upload_key = SignKey::generate(KeyType::Ed25519, None).expect("server key");
    let upload_cmd = Arc::new(Mutex::new(None));
    let received = Arc::new(Mutex::new(Vec::new()));
    let (ul_port, ul_server) = spawn_loopback_server(
        upload_key,
        "deploy",
        "s3cret",
        upload_cmd.clone(),
        LoopbackAction::ReceiveUpload {
            expected_len: payload.len(),
            received: received.clone(),
        },
    );

    let local_upload = temp.path().join("upload.bin");
    std::fs::write(&local_upload, &payload).expect("write local upload file");
    let ul_host = Host::parse(&format!("deploy@127.0.0.1:{ul_port}")).with_password("s3cret");
    let ul_err = backend
        .upload(
            &ul_host,
            &local_upload,
            PathBuf::from("/remote/out.bin").as_path(),
        )
        .expect_err("sunset loopback server omits exit-status");
    ul_server.join().expect("upload server finishes");

    assert!(format!("{ul_err}").contains("ssh session closed without exit status"));
    assert_eq!(*received.lock().expect("received lock"), payload);
    assert_eq!(
        upload_cmd.lock().expect("cmd lock").as_deref(),
        Some("dd bs=1 count=70000 > '/remote/out.bin'")
    );
}

#[test]
fn hashed_known_hosts_entries_match_and_detect_mismatch_and_revocation() {
    let temp = tempfile::tempdir().expect("temp dir");
    let kh_path = temp.path().join("known_hosts");
    let clock = Arc::new(SimulatedClock::new(Duration::ZERO));

    let key_a = SignKey::generate(KeyType::Ed25519, None).expect("generate key A");
    let key_b = SignKey::generate(KeyType::Ed25519, None).expect("generate key B");

    let mut wire_a = Vec::new();
    sunset::sshwire::ssh_push_vec(&mut wire_a, &key_a.pubkey()).expect("encode key A");
    let key_a_b64 = base64::engine::general_purpose::STANDARD.encode(&wire_a);

    let salt = [0x42u8; 20];
    let salt_b64 = base64::engine::general_purpose::STANDARD.encode(salt);
    let mut mac = Hmac::<Sha1>::new_from_slice(&salt).expect("hmac key");
    mac.update(b"[127.0.0.1]:2222");
    let hash_b64 = base64::engine::general_purpose::STANDARD.encode(mac.finalize().into_bytes());

    let line = format!("|1|{salt_b64}|{hash_b64} ssh-ed25519 {key_a_b64}\n");
    std::fs::write(&kh_path, &line).expect("write hashed known_hosts");

    let yes_backend = SunsetBackend::new(
        SunsetBackendConfig::new()
            .with_host_key_checking(HostKeyChecking::Yes)
            .with_known_hosts_file(&kh_path),
        clock,
    );
    let host = Host::parse("deploy@127.0.0.1:2222");

    yes_backend
        .verify_host_key(&host, &key_a.pubkey())
        .expect("hashed known_hosts entry must match key A");

    let mismatch_err = yes_backend
        .verify_host_key(&host, &key_b.pubkey())
        .expect_err("hashed known_hosts entry must reject key B");
    assert!(matches!(
        mismatch_err.current_context(),
        SshKitError::HostKey(_)
    ));

    let revoked_line = format!("@revoked |1|{salt_b64}|{hash_b64} ssh-ed25519 {key_a_b64}\n");
    std::fs::write(&kh_path, revoked_line).expect("write revoked hashed known_hosts");
    let revoked_err = yes_backend
        .verify_host_key(&host, &key_a.pubkey())
        .expect_err("revoked hashed known_hosts entry must reject key A");
    assert!(matches!(
        revoked_err.current_context(),
        SshKitError::HostKey(_)
    ));
}

#[test]
fn known_hosts_propagates_io_errors_and_sets_private_unix_permissions() {
    let temp = tempfile::tempdir().expect("temp dir");
    let clock = Arc::new(SimulatedClock::new(Duration::ZERO));
    let key = SignKey::generate(KeyType::Ed25519, None).expect("generate key");
    let host = Host::parse("deploy@127.0.0.1:2222");

    // Passing a directory as known_hosts_file triggers a non-NotFound I/O error.
    let dir_as_file = temp.path().join("known_hosts_dir");
    std::fs::create_dir(&dir_as_file).expect("create dir");
    let err_backend = SunsetBackend::new(
        SunsetBackendConfig::new()
            .with_host_key_checking(HostKeyChecking::AcceptNew)
            .with_known_hosts_file(&dir_as_file),
        clock.clone(),
    );
    let io_err = err_backend
        .verify_host_key(&host, &key.pubkey())
        .expect_err("reading directory as known_hosts must fail");
    assert!(matches!(io_err.current_context(), SshKitError::HostKey(_)));

    // Creating a new .ssh/known_hosts sets 0700 on .ssh and 0600 on known_hosts on Unix.
    let ssh_dir = temp.path().join(".ssh");
    let kh_path = ssh_dir.join("known_hosts");
    let tofu_backend = SunsetBackend::new(
        SunsetBackendConfig::new()
            .with_host_key_checking(HostKeyChecking::AcceptNew)
            .with_known_hosts_file(&kh_path),
        clock,
    );
    tofu_backend
        .verify_host_key(&host, &key.pubkey())
        .expect("AcceptNew creates known_hosts");

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let dir_mode = std::fs::metadata(&ssh_dir)
            .expect("stat .ssh dir")
            .permissions()
            .mode()
            & 0o777;
        let file_mode = std::fs::metadata(&kh_path)
            .expect("stat known_hosts")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(dir_mode, 0o700);
        assert_eq!(file_mode, 0o600);
    }
}

#[test]
fn rejects_proxy_jump_and_pty_requests() {
    let temp = tempfile::tempdir().expect("temp dir");
    let clock = Arc::new(SimulatedClock::new(Duration::ZERO));
    let backend = SunsetBackend::new(
        SunsetBackendConfig::new().with_host_key_checking(HostKeyChecking::No),
        clock,
    );

    let proxy_host =
        Host::parse("deploy@127.0.0.1:2222").via(Host::parse("bastion@127.0.0.1:2200"));
    let exec_proxy_err = backend
        .execute(&proxy_host, &Command::new("id"))
        .expect_err("proxy host must fail execute");
    assert!(matches!(
        exec_proxy_err.current_context(),
        SshKitError::Operation(_)
    ));

    let upload_proxy_err = backend
        .upload(
            &proxy_host,
            &temp.path().join("missing.bin"),
            PathBuf::from("/remote/out.bin").as_path(),
        )
        .expect_err("proxy host must fail upload");
    assert!(matches!(
        upload_proxy_err.current_context(),
        SshKitError::Operation(_)
    ));

    let download_proxy_err = backend
        .download(
            &proxy_host,
            PathBuf::from("/remote/in.bin").as_path(),
            &temp.path().join("local.bin"),
        )
        .expect_err("proxy host must fail download");
    assert!(matches!(
        download_proxy_err.current_context(),
        SshKitError::Operation(_)
    ));

    let direct_host = Host::parse("deploy@127.0.0.1:2222");
    let pty_err = backend
        .execute(&direct_host, &Command::new("top").pty())
        .expect_err("PTY command must fail execute");
    assert!(matches!(
        pty_err.current_context(),
        SshKitError::Operation(_)
    ));
}
