use foundation_sandbox::host_client::{
    resolve_sandbox_route, HostIdentity, HostName, NamedHostError, SandboxRoute,
};
use foundation_sandbox::shared::ids::SlaveName;

fn route(host: &str, id: &str) -> SandboxRoute {
    SandboxRoute {
        host: host.parse().expect("valid host"),
        identity: HostIdentity::new([2; 32]),
        name: "build".parse().expect("valid name"),
        id: id.parse().expect("valid identifier"),
    }
}

// WHY: A command without a host must identify exactly one sandbox.
// WHAT: Both registered host names appear in order when two sandboxes match.
#[test]
fn ambiguous_name_reports_the_known_hosts() {
    let name: SlaveName = "build".parse().expect("valid name");
    let routes = [
        route("lab", "000000000002"),
        route("darktower", "000000000001"),
    ];
    let error = resolve_sandbox_route(&routes, &name, None).expect_err("ambiguous sandbox");
    assert_eq!(
        error,
        NamedHostError::AmbiguousSandbox {
            name,
            hosts: [
                "darktower".parse::<HostName>().expect("valid host"),
                "lab".parse::<HostName>().expect("valid host"),
            ]
            .into(),
        }
    );
}

#[cfg(all(
    not(target_family = "wasm"),
    feature = "deployment-registry-files",
    feature = "control"
))]
mod files;

#[cfg(all(
    feature = "control",
    any(
        all(not(target_family = "wasm"), feature = "deployment-registry-files"),
        feature = "host-registry-db-tests"
    )
))]
mod contract;

#[cfg(all(
    not(target_family = "wasm"),
    feature = "control",
    feature = "host-registry-db-tests"
))]
mod database;

#[test]
fn personal_identity_hashes_versioned_fields_and_checks_persisted_values() {
    use foundation_sandbox::shared::personal_host::PersonalHostKey;
    let alice = PersonalHostKey::new("Personal", "Alice@example.test").unwrap();
    let bob = PersonalHostKey::new("personal", "bob@example.test").unwrap();
    assert_ne!(alice.digest(), bob.digest());
    assert_eq!(
        alice.digest(),
        "b736ab1c408ea7a2801aaf30c2ea00ce68533d9a779db78fbefa025688ca4038"
    );
    assert_eq!(
        serde_json::from_value::<PersonalHostKey>(serde_json::to_value(&alice).unwrap()).unwrap(),
        alice
    );
    assert!(serde_json::from_str::<PersonalHostKey>(r#"{"name":"local","owner":"*"}"#).is_err());
}
