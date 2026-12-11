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
                    host: PersonalHostKey::new(name, owner).expect("valid personal host"),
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
    migration_contract(registry).await;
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

    let lab: HostName = "lab".parse().expect("valid host name");
    let alice = personal_host("lab", "alice@example.test", "alice@example.test", 1);
    let bob = personal_host("lab", "bob@example.test", "bob@example.test", 2);
    let guest = personal_host("lab", "bob@example.test", "alice@example.test", 2);
    for entry in [&alice, &bob, &guest] {
        registry
            .insert_host(entry.clone())
            .await
            .expect("insert a personal host");
    }
    assert!(matches!(
        registry.host(&lab).await,
        Err(NamedHostError::AmbiguousHost { .. })
    ));
    assert_eq!(
        registry
            .select_host(&lab, Some("alice@example.test"), None)
            .await
            .expect("select the owner"),
        alice
    );
    assert_eq!(
        registry
            .select_host(&lab, Some("bob@example.test"), Some("alice@example.test"))
            .await
            .expect("select the invited user"),
        guest
    );
    assert_eq!(
        registry
            .select_host(&lab, Some("bob@example.test"), Some("bob@example.test"))
            .await
            .expect("select the owner"),
        bob
    );
    assert!(matches!(
        registry
            .insert_host(personal_host(
                "lab",
                "bob@example.test",
                "third@example.test",
                3
            ))
            .await,
        Err(NamedHostError::HostConflict { .. })
    ));
    assert_eq!(registry.hosts().await.expect("read the hosts").len(), 4);
}

/// Check personal host migration.
async fn migration_contract(registry: &dyn HostRegistry) {
    let legacy: HostName = "legacy".parse().expect("valid host name");
    let legacy_identity = HostIdentity::new([9; 32]);
    let previous = RegisteredHost {
        registration: HostRegistration {
            name: legacy.clone(),
            endpoint: HostEndpoint::Cloudflare {
                url: "https://original.example/".to_string(),
            },
            credential: "old-credential".to_string(),
        },
        identity: legacy_identity.clone(),
    };
    registry
        .insert_host(previous.clone())
        .await
        .expect("insert the legacy host");
    let saved_route = route("legacy", legacy_identity, "000000000001");
    registry
        .insert_route(saved_route.clone())
        .await
        .expect("insert the route");
    let mut enrolled = previous.clone();
    enrolled.registration.credential = "new-credential".to_string();
    enrolled.registration.endpoint = HostEndpoint::CloudflarePersonal {
        url: "https://original.example/".to_string(),
        session: PersonalHostSession {
            host: PersonalHostKey::new("legacy", "owner@example.test").expect("valid host"),
            signed_in_email: "owner@example.test".to_string(),
            application: "application".to_string(),
            audience: "audience".to_string(),
        },
    };
    let mut other = enrolled.clone();
    other.identity = HostIdentity::new([199; 32]);
    assert!(matches!(
        registry.migrate_personal_host(&previous, other).await,
        Err(NamedHostError::HostIdentityChanged { .. })
    ));
    assert_eq!(
        registry.host(&legacy).await.expect("read the legacy host"),
        previous
    );
    registry
        .migrate_personal_host(&previous, enrolled.clone())
        .await
        .expect("migrate the host");
    assert_eq!(
        registry
            .host(&legacy)
            .await
            .expect("read the migrated host"),
        enrolled
    );
    assert_eq!(
        registry
            .routes(&saved_route.name)
            .await
            .expect("read the route"),
        vec![saved_route.clone()]
    );
    route_contract(registry, &saved_route).await;
}

/// Check route insertion, replacement and removal.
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
