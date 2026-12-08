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
