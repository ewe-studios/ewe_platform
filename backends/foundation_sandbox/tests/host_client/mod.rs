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
    let alice = PersonalHostKey::new(
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        "Alice@example.test",
        "Personal",
    )
    .unwrap();
    let bob = PersonalHostKey::new(
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        "bob@example.test",
        "personal",
    )
    .unwrap();
    let other_account = PersonalHostKey::new(
        "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
        "alice@example.test",
        "personal",
    )
    .unwrap();
    let other_plane = PersonalHostKey::new(
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        "alice@example.test",
        "prod",
    )
    .unwrap();
    assert_ne!(alice.digest(), bob.digest());
    assert_ne!(alice.digest(), other_account.digest());
    assert_ne!(alice.digest(), other_plane.digest());
    assert_eq!(alice.account(), "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa");
    assert_eq!(
        alice.digest(),
        "e25cd20b2d069d7d78e9242a7402d1dfd42ab96da68877c3629d32f310f3348a"
    );
    assert_eq!(
        serde_json::from_value::<PersonalHostKey>(serde_json::to_value(&alice).unwrap()).unwrap(),
        alice
    );
    let mut previous = serde_json::to_value(&alice).unwrap();
    previous["version"] = serde_json::json!(1);
    assert!(serde_json::from_value::<PersonalHostKey>(previous).is_err());
    assert!(PersonalHostKey::new("unverified", "alice@example.test", "personal").is_err());
    assert!(serde_json::from_str::<PersonalHostKey>(
        r#"{"name":"personal","owner":"alice@example.test"}"#
    )
    .is_err());
}
