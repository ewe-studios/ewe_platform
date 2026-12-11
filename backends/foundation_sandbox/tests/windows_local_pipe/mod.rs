//! Native Windows access control probe for a private management pipe.

use std::{path::Path, process::Command, time::Duration};

#[test]
fn windows_named_pipe_is_account_scoped() {
    let disposable_runner = std::env::var_os("GITHUB_ACTIONS").is_some_and(|value| value == "true")
        && std::env::var_os("RUNNER_ENVIRONMENT").is_some_and(|value| value == "github-hosted");
    if !disposable_runner {
        eprintln!("Run the PowerShell probe on a disposable native Windows host.");
        return;
    }
    run_account_probe(None);
    let name = foundation_nativeapis::native::windows_pipe::WindowsPipeName::new(format!(
        "ewe-win-account-test-{}",
        std::process::id(),
    ))
    .unwrap();
    let _listener =
        foundation_nativeapis::native::windows_pipe::PrivatePipeListener::bind(name.clone(), 4096)
            .unwrap();
    run_account_probe(Some(name.as_str()));
    verify_foreign_owner_rejected();
}

fn run_account_probe(name: Option<&str>) {
    let mut command = account_probe_command();
    if let Some(name) = name {
        command.args(["-ProductPipe", name]);
    }
    wait_for_probe(command.spawn().expect("start the Windows named pipe proof"));
}

fn account_probe_command() -> Command {
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/windows_local_pipe/probe.ps1");
    let mut command = Command::new("pwsh.exe");
    command
        .args(["-NoLogo", "-NoProfile", "-NonInteractive", "-File"])
        .arg(script);
    command
}

fn wait_for_probe(mut child: std::process::Child) {
    let ctx = foundation_context::Ctx::host();
    let clock = ctx.clock();
    let deadline = clock.now() + Duration::from_secs(60);
    loop {
        if let Some(status) = child
            .try_wait()
            .expect("wait for the Windows named pipe proof")
        {
            assert!(status.success(), "Windows named pipe proof: {status}");
            return;
        }
        if clock.now() >= deadline {
            child.kill().expect("stop the Windows named pipe proof");
            child.wait().expect("reap the Windows named pipe proof");
            panic!("Windows named pipe proof timed out");
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn verify_foreign_owner_rejected() {
    use std::{
        io::{BufRead as _, BufReader, ErrorKind, Write as _},
        process::Stdio,
        sync::mpsc,
    };

    use foundation_nativeapis::native::windows_pipe::{PrivatePipeStream, WindowsPipeName};

    let name = WindowsPipeName::new(format!("ewe-win-foreign-{}", std::process::id())).unwrap();
    let timeout = Duration::from_secs(10);
    let mut child = account_probe_command()
        .args(["-ProductPipe", name.as_str(), "-Squat"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("start the second account's pipe");
    let output = child.stdout.take().unwrap();
    let (send, receiver) = mpsc::channel();
    let reader = std::thread::spawn(move || {
        for line in BufReader::new(output).lines() {
            let line = line.expect("read foreign pipe status");
            if line == "FOREIGN_PIPE_READY" {
                let _ = send.send(());
            } else {
                println!("{line}");
            }
        }
    });
    let ready = receiver.recv_timeout(timeout);
    let result = ready
        .as_ref()
        .ok()
        .map(|()| PrivatePipeStream::connect(&name, 4096, timeout));
    let ack = child.stdin.take().unwrap().write_all(b"checked\n");
    wait_for_probe(child);
    reader.join().expect("join the foreign pipe status reader");
    ready.expect("foreign pipe bound");
    ack.expect("release the foreign pipe");
    let rejected = result.unwrap().unwrap_err();
    assert_eq!(rejected.kind(), ErrorKind::PermissionDenied);
    assert_eq!(rejected.to_string(), "unexpected named pipe owner");
}

#[test]
fn windows_named_pipe_releases_pending_operations() {
    use std::{
        io::{ErrorKind, Read as _, Write as _},
        sync::{mpsc, Arc},
    };

    use foundation_nativeapis::native::windows_pipe::{
        PipeWaker, PrivatePipeListener, PrivatePipeStream, WindowsPipeName,
    };

    let name = WindowsPipeName::new(format!("ewe-win-test-{}", std::process::id())).unwrap();
    let timeout = Duration::from_secs(5);
    let listener = PrivatePipeListener::bind(name.clone(), 4096).unwrap();
    assert_eq!(listener.accept().unwrap_err().kind(), ErrorKind::WouldBlock);
    assert_eq!(
        PrivatePipeListener::bind(name.clone(), 4096)
            .err()
            .unwrap()
            .kind(),
        ErrorKind::PermissionDenied
    );

    let mut client = PrivatePipeStream::connect(&name, 4096, timeout).unwrap();
    let ctx = foundation_context::Ctx::host();
    let clock = ctx.clock();
    let deadline = clock.now() + timeout;
    let mut server = loop {
        match listener.accept() {
            Ok(stream) => break stream,
            Err(error) if error.kind() == ErrorKind::WouldBlock => {
                assert!(clock.now() < deadline, "accept the verified owner");
                std::thread::sleep(Duration::from_millis(5));
            }
            Err(error) => panic!("accept the verified owner: {error}"),
        }
    };
    let (read_wake, ready) = mpsc::channel();
    let mut buffer = [0; 1];
    let pending_read = server.read(&mut buffer).unwrap_err();
    assert_eq!(pending_read.kind(), ErrorKind::WouldBlock);
    let read_waker: PipeWaker = Arc::new(move || {
        let _ = read_wake.send(());
    });
    server.set_read_waker(&read_waker);
    let (write_wake, delivered) = mpsc::channel();
    match client.write(b"x") {
        Ok(count) => assert_eq!(count, 1),
        Err(error) if error.kind() == ErrorKind::WouldBlock => {
            let write_waker: PipeWaker = Arc::new(move || {
                let _ = write_wake.send(());
            });
            client.set_write_waker(&write_waker);
            delivered.recv_timeout(timeout).expect("wake the writer");
            assert_eq!(client.write(b"x").unwrap(), 1);
        }
        Err(error) => panic!("write to the verified owner: {error}"),
    }
    ready.recv_timeout(timeout).expect("wake the reader");
    assert_eq!(server.read(&mut buffer).unwrap(), 1);
    assert_eq!(&buffer, b"x");

    // Dropping the connected stream drains its pending read. Dropping the
    // listener cancels its pending accept and frees the original name.
    assert_eq!(
        server.read(&mut buffer).unwrap_err().kind(),
        ErrorKind::WouldBlock
    );
    drop(server);
    drop(client);
    drop(listener);
    let _replacement = PrivatePipeListener::bind(name, 4096).expect("rebind after cancellation");
}

#[cfg(feature = "native-lan")]
mod shared_manager;
