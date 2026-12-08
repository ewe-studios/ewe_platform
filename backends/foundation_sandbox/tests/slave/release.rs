//! Run commands and a declared service through the standalone guest executable.

use std::path::PathBuf;
use std::time::Duration;

use super::support::{
    drain, exec_request, exit_of, plain_prepare, stdout_of, wait_until, SlaveProcess, TempDir,
};

#[test]
fn packaged_slave_runs_commands_and_declared_services() {
    let program = std::env::var_os("EWE_STANDALONE_SLAVE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_BIN_EXE_agent-sandbox-slave")));
    let work = TempDir::new("release-service");
    let manifest = work.join("services.json");
    std::fs::write(
        &manifest,
        r#"{
          "manifest_version": 2,
          "entries": [{"services": [{
            "name": "release-check",
            "command": ["/bin/sh", "-c", "printf ready > service-ready"],
            "endpoints": [{"kind": "tcp", "address": "127.0.0.1:7443"}],
            "restart": "never"
          }]}]
        }"#,
    )
    .expect("write the service manifest");

    let mut slave = SlaveProcess::start_packaged(&program, &manifest);
    let info = slave.caller.info().expect("read the guest information");
    assert!(!info.prepared);
    assert!(!info.can_control);
    slave.prepare(&plain_prepare(
        work.path().to_str().expect("UTF-8 work directory"),
    ));
    let marker = work.join("service-ready");
    wait_until(
        || std::fs::read(&marker).is_ok_and(|bytes| bytes == b"ready"),
        Duration::from_secs(5),
    );
    assert_eq!(
        std::fs::read(marker).expect("read the service marker"),
        b"ready"
    );
    let events = drain(
        slave
            .caller
            .exec(exec_request(
                "0000000000000001",
                &["/bin/echo", "released slave"],
            ))
            .expect("the command starts"),
    );
    assert_eq!(stdout_of(&events), b"released slave\n");
    assert_eq!(exit_of(&events), (Some(0), None));
    slave.caller.shutdown(0).expect("stop the packaged slave");
    assert_eq!(slave.wait(), 0);
}
