use foundation_sandbox::native::firecracker::linked::jailed_monitor_arguments;
use std::ffi::OsString;

fn jailer_args() -> Vec<OsString> {
    [
        "--id",
        "000000000001",
        "--start-time-us",
        "12",
        "--start-time-cpu-us",
        "34",
        "--parent-cpu-time-us",
        "56",
        "firecracker",
    ]
    .map(OsString::from)
    .to_vec()
}

#[test]
fn accepts_the_upstream_jailer_prefix_and_uses_private_paths() {
    let args = jailed_monitor_arguments(&jailer_args()).unwrap().unwrap();
    assert_eq!(
        args,
        [
            "firecracker",
            "--id",
            "000000000001",
            "--start-time-us",
            "12",
            "--start-time-cpu-us",
            "34",
            "--parent-cpu-time-us",
            "56",
            "--api-sock",
            "/fc.sock",
            "--log-path",
            "/vmm.log",
            "--level",
            "Warning",
        ]
    );
}

#[test]
fn rejects_invalid_jailer_arguments_and_leaves_the_operator_arguments_alone() {
    let normal = ["create", "--name", "example", "--driver", "firecracker"].map(OsString::from);
    assert!(jailed_monitor_arguments(&normal).unwrap().is_none());

    let mut invalid = jailer_args();
    invalid[1] = "../other-guest".into();
    assert!(jailed_monitor_arguments(&invalid).is_err());

    let mut invalid = jailer_args();
    invalid.swap(2, 4);
    assert!(jailed_monitor_arguments(&invalid).is_err());

    let mut invalid = jailer_args();
    invalid.push("--no-seccomp".into());
    assert!(jailed_monitor_arguments(&invalid).is_err());
}

#[test]
fn firecracker_launch_request_preserves_default_and_explicit_modes() {
    use foundation_sandbox::shared::ids::DriverId;
    use foundation_sandbox::shared::spec::{FirecrackerLaunch, RootFs, SandboxSpec};

    let mut spec = SandboxSpec::new(RootFs::HostDefault);
    spec.driver = Some(DriverId::Firecracker);
    let old = serde_json::to_value(&spec).expect("encode a default request");
    assert!(old.get("firecracker_launch").is_none());
    let old: SandboxSpec = serde_json::from_value(old).expect("decode an old request");
    assert_eq!(old.firecracker_launch, FirecrackerLaunch::HostDefault);

    let mut docker = SandboxSpec::new(RootFs::HostDefault);
    docker.driver = Some(DriverId::Docker);
    assert!(docker
        .select_firecracker_launch(FirecrackerLaunch::Unjailed)
        .is_err());
    assert_eq!(docker.firecracker_launch, FirecrackerLaunch::HostDefault);

    spec.select_firecracker_launch(FirecrackerLaunch::Unjailed)
        .expect("select the direct Firecracker launch");
    let request = serde_json::to_value(&spec).expect("encode a direct request");
    assert_eq!(request["firecracker_launch"], "unjailed");
    let request: SandboxSpec = serde_json::from_value(request).expect("decode a direct request");
    assert_eq!(request.firecracker_launch, FirecrackerLaunch::Unjailed);
    assert!(request.firecracker_launch.validate(request.driver).is_ok());
    assert!(request
        .firecracker_launch
        .validate(Some(DriverId::Docker))
        .is_err());
}
