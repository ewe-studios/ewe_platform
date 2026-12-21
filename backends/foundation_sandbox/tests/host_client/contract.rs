//! The host storage contract that every adapter must satisfy.

use foundation_context::Ctx;
use foundation_sandbox::host_client::{
    HostCredentialStore, HostEndpoint, HostIdentity, HostName, HostRegistration, HostRegistry,
    NamedHostError, RegisteredHost, SandboxRoute,
};
use foundation_sandbox::shared::personal_host::{PersonalHostKey, PersonalHostSession};
use foundation_sandbox::shared::Secret;

fn host(name: &str, identity: u8, credential: &str) -> RegisteredHost {
    RegisteredHost {
        registration: HostRegistration {
            name: name.parse().expect("valid host name"),
            endpoint: HostEndpoint::WireGuard {
                address: "tower.example.net".to_string(),
                port: 51_820,
            },
            credential: credential.to_string(),
        },
        identity: HostIdentity::new([identity; 32]),
    }
}

fn personal_host(name: &str, owner: &str, signed_in: &str, id: u8) -> RegisteredHost {
    RegisteredHost {
        registration: HostRegistration {
            name: name.parse().expect("valid host name"),
            endpoint: HostEndpoint::CloudflarePersonal {
                url: format!("https://host-{id}.example"),
                session: PersonalHostSession {
                    host: PersonalHostKey::new("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", owner, "lab")
                        .expect("valid personal host"),
                    signed_in_email: signed_in.to_string(),
                    application: format!("application-{id}"),
                    audience: format!("audience-{id}"),
                },
            },
            credential: format!("credential-{id}"),
        },
        identity: HostIdentity::new([id; 32]),
    }
}

fn route(host: &str, identity: HostIdentity, id: &str) -> SandboxRoute {
    SandboxRoute {
        host: host.parse().expect("valid host name"),
        identity,
        name: "build".parse().expect("valid sandbox name"),
        id: id.parse().expect("valid sandbox identifier"),
    }
}

/// Run the shared checks against one host registry and credential store.
// The contract is one ordered scenario. A split would hide the order.
#[allow(clippy::too_many_lines)]
pub(super) async fn host_contract(
    ctx: &Ctx,
    registry: &dyn HostRegistry,
    credentials: &dyn HostCredentialStore,
) {
    credential_contract(ctx, credentials).await;
    host_selection_contract(registry).await;
}

/// Check insertion, replacement and removal of credentials.
async fn credential_contract(ctx: &Ctx, credentials: &dyn HostCredentialStore) {
    let first = Secret::new("first-secret");
    let reference = credentials
        .insert(ctx, &first)
        .await
        .expect("insert a credential");
    assert_eq!(
        credentials
            .read(&reference)
            .await
            .expect("read the credential")
            .expose(),
        "first-secret"
    );
    let second = Secret::new("second-secret");
    assert!(matches!(
        credentials
            .replace_if_current(ctx, &reference, &Secret::new("stale"), &second)
            .await,
        Err(NamedHostError::CredentialChanged)
    ));
    credentials
        .replace_if_current(ctx, &reference, &first, &second)
        .await
        .expect("replace the credential");
    assert_eq!(
        credentials
            .read(&reference)
            .await
            .expect("read the replacement")
            .expose(),
        "second-secret"
    );
    assert!(matches!(
        credentials.remove_if_current(ctx, &reference, &first).await,
        Err(NamedHostError::CredentialChanged)
    ));
    credentials
        .remove_if_current(ctx, &reference, &second)
        .await
        .expect("remove the credential");
    assert!(matches!(
        credentials.read(&reference).await,
        Err(NamedHostError::CredentialFailure)
    ));
}

/// Check host insertion and personal host selection.
async fn host_selection_contract(registry: &dyn HostRegistry) {
    let name: HostName = "darktower".parse().expect("valid host name");
    let saved = host("darktower", 7, "darktower-credential");
    registry
        .insert_host(saved.clone())
        .await
        .expect("insert a host");
    assert_eq!(registry.host(&name).await.expect("read the host"), saved);
    assert!(matches!(
        registry.insert_host(saved).await,
        Err(NamedHostError::HostConflict { .. })
    ));

    let alice = personal_host("alice-lab", "alice@example.test", "alice@example.test", 1);
    let bob = personal_host("bob-lab", "bob@example.test", "bob@example.test", 2);
    let guest = personal_host("guest-lab", "bob@example.test", "alice@example.test", 2);
    for entry in [&alice, &bob, &guest] {
        registry
            .insert_host(entry.clone())
            .await
            .expect("insert a personal alias");
        assert_eq!(
            registry.host(&entry.registration.name).await.unwrap(),
            *entry
        );
    }
    assert!(matches!(
        registry
            .insert_host(personal_host(
                "alice-lab",
                "bob@example.test",
                "bob@example.test",
                2
            ))
            .await,
        Err(NamedHostError::HostConflict { .. })
    ));
    assert!(matches!(
        registry
            .insert_host(personal_host(
                "different-lab",
                "bob@example.test",
                "third@example.test",
                3
            ))
            .await,
        Err(NamedHostError::HostConflict { .. })
    ));

    let mut other_account = alice.clone();
    other_account.registration.name = "other-lab".parse().unwrap();
    let HostEndpoint::CloudflarePersonal { session, url } =
        &mut other_account.registration.endpoint
    else {
        panic!("the fixture must use an Access session");
    };
    session.host = PersonalHostKey::new(
        "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
        "alice@example.test",
        "lab",
    )
    .unwrap();
    *url = "https://other-account.example".into();
    other_account.identity = HostIdentity::new([3; 32]);
    registry
        .insert_host(other_account.clone())
        .await
        .expect("save the other account");
    let (first_key, _) = alice.registration.endpoint.personal_plane().unwrap();
    let (second_key, _) = other_account
        .registration
        .endpoint
        .personal_plane()
        .unwrap();
    assert_eq!(
        registry.personal_hosts(first_key).await.unwrap(),
        vec![alice.clone()]
    );
    assert_eq!(
        registry.personal_hosts(second_key).await.unwrap(),
        vec![other_account.clone()]
    );
    assert_eq!(
        registry.host(&alice.registration.name).await.unwrap(),
        alice
    );
    assert_eq!(
        registry
            .host(&other_account.registration.name)
            .await
            .unwrap(),
        other_account
    );

    let saved_route = route("other-lab", other_account.identity, "000000000001");
    registry
        .insert_route(saved_route.clone())
        .await
        .expect("insert the current route");
    route_contract(registry, &saved_route).await;
}

/// Check route replacement, conflicts and removal.
async fn route_contract(registry: &dyn HostRegistry, saved_route: &SandboxRoute) {
    assert!(matches!(
        registry.insert_route(saved_route.clone()).await,
        Err(NamedHostError::DuplicateRoute { .. })
    ));
    let mut replacement = saved_route.clone();
    replacement.id = "000000000002".parse().expect("valid identifier");
    registry
        .replace_route(saved_route, replacement.clone())
        .await
        .expect("replace the route");
    assert_eq!(
        registry
            .routes(&saved_route.name)
            .await
            .expect("read the replaced route"),
        vec![replacement.clone()]
    );
    let mut stale = saved_route.clone();
    stale.id = "000000000003".parse().expect("valid identifier");
    let mut wrong = replacement.clone();
    wrong.id = "000000000004".parse().expect("valid identifier");
    assert_eq!(
        registry.replace_route(&stale, wrong).await,
        Err(NamedHostError::RegistryFailure)
    );
    registry
        .remove_route(&replacement)
        .await
        .expect("remove the route");
    registry
        .remove_route(&replacement)
        .await
        .expect("remove the route again");
    let remaining = registry
        .routes(&saved_route.name)
        .await
        .expect("read the routes");
    assert_eq!(remaining, Vec::new());
    assert!(matches!(
        registry
            .insert_route(route("unknown", HostIdentity::new([1; 32]), "000000000005"))
            .await,
        Err(NamedHostError::UnknownHost { .. })
    ));
}
