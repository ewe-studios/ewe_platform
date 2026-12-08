use std::path::PathBuf;

use foundation_context::Ctx;
use foundation_nativeapis::native::vfs::NativeFs;
use foundation_sandbox::host_client::{
    FileHostCredentials, FileHostRegistry, HostCredentials, HostEndpoint, HostRegistration,
    HostRegistry, RegisteredHost,
};
use foundation_sandbox::shared::{ids::SandboxId, limits::SandboxLimits, Secret};

struct TestDirectory(PathBuf);

impl TestDirectory {
    fn new(ctx: &Ctx) -> Self {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join(format!(".host-registry-test-{}", SandboxId::generate(ctx)));
        std::fs::create_dir(&path).expect("create the test registry directory");
        Self(path)
    }
}

impl Drop for TestDirectory {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).expect("remove the test registry");
    }
}

// WHY: A restarted client must retain the original host and sandbox identities.
// WHAT: Both records can be read through a new file registry instance.
#[test]
fn a_new_file_registry_reopens_the_saved_route() {
    crate::pool::block_on(async {
        let ctx = Ctx::host();
        let directory = TestDirectory::new(&ctx);
        let route = super::route("darktower", "000000000001");
        let host = RegisteredHost {
            registration: HostRegistration {
                name: route.host.clone(),
                endpoint: HostEndpoint::WireGuard {
                    address: "tower.example.net".to_string(),
                    port: 51_820,
                },
                credential: "tower-device".to_string(),
            },
            identity: route.identity.clone(),
        };

        let files = NativeFs::new(&directory.0).expect("open the test registry directory");
        let registry = FileHostRegistry::new(&ctx, files);
        registry
            .insert_host(host.clone())
            .await
            .expect("register host");
        registry
            .insert_route(route.clone())
            .await
            .expect("save route");
        drop(registry);

        let files = NativeFs::new(&directory.0).expect("reopen the test registry directory");
        let registry = FileHostRegistry::new(&ctx, files);
        let records = registry.routes(&route.name).await.expect("read routes");
        assert_eq!(registry.host(&route.host).await.expect("read host"), host);
        assert_eq!(records, vec![route]);
    });
}

// WHY: A local service keeps its identity across process restarts.
// WHAT: A separate context reads the fingerprint stored by the first process.
#[test]
fn a_new_context_reuses_the_local_host_identity() {
    crate::pool::block_on(async {
        let ctx = Ctx::host();
        ctx.store(foundation_core::env::system(&ctx).expect("construct the host effects"));
        let directory = TestDirectory::new(&ctx);
        let files = NativeFs::new(&directory.0).expect("open the test registry directory");
        let first = FileHostRegistry::new(&ctx, files)
            .local_identity(&ctx)
            .await
            .expect("generate the local identity");

        let restarted = Ctx::host();
        let files = NativeFs::new(&directory.0).expect("reopen the test registry directory");
        let reopened = FileHostRegistry::new(&restarted, files)
            .local_identity(&restarted)
            .await
            .expect("read the existing identity");
        assert_eq!(first, reopened);
    });
}

// WHY: A client restart must keep the private credential for its host.
// WHAT: A new store reads the exact value through only its saved reference.
#[test]
fn the_private_store_reopens_the_host_credential() {
    crate::pool::block_on(async {
        let ctx = Ctx::host();
        let directory = TestDirectory::new(&ctx);
        let limits = SandboxLimits::default();
        let files = NativeFs::new(&directory.0).expect("open the test registry directory");
        let store = FileHostCredentials::new(files, &limits);
        let token = Secret::new("known-host-token");
        let reference = store
            .store(&ctx, &token)
            .await
            .expect("save the credential");
        assert!(reference.parse::<SandboxId>().is_ok());
        drop(store);

        let files = NativeFs::new(&directory.0).expect("reopen the test registry directory");
        let reopened = FileHostCredentials::new(files, &limits);
        let stored = reopened
            .read(&reference)
            .await
            .expect("read the credential");
        assert_eq!(stored.expose(), token.expose());
    });
}

#[cfg(feature = "testing")]
mod routing {
    use std::collections::BTreeMap;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    use foundation_sandbox::host_client::{
        HostIdentity, HostSession, HostTransport, NamedHostClient, NamedHostError,
        NamedHostServices,
    };
    use foundation_sandbox::shared::control::testing::{spec, ScriptedSlave, SimDriver};
    use foundation_sandbox::shared::ids::{DriverId, SlaveName};
    use foundation_sandbox::shared::rpc::messages::ProbeResponse;

    use super::{
        Ctx, FileHostCredentials, FileHostRegistry, HostEndpoint, HostRegistration, NativeFs,
        SandboxLimits, Secret, TestDirectory,
    };
    use crate::control::support;

    #[derive(Default)]
    struct Transport {
        hosts: BTreeMap<String, (String, HostSession)>,
        attempts: AtomicUsize,
    }

    #[async_trait::async_trait]
    impl HostTransport for Transport {
        async fn local(&self) -> Result<HostSession, NamedHostError> {
            panic!("the selected hosts are remote");
        }

        async fn connect(
            &self,
            endpoint: &HostEndpoint,
            token: Secret,
        ) -> Result<HostSession, NamedHostError> {
            self.attempts.fetch_add(1, Ordering::Relaxed);
            let HostEndpoint::Cloudflare { url } = endpoint else {
                panic!("the registered hosts use HTTPS");
            };
            let (expected_token, session) = &self.hosts[url];
            assert_eq!(token.expose(), expected_token.as_str());
            Ok(HostSession {
                identity: session.identity.clone(),
                probe: session.probe.clone(),
                provider: Arc::clone(&session.provider),
            })
        }
    }

    #[test]
    fn named_lookup_qualifies_an_ambiguous_route_after_restart() {
        let _serial = support::serial();
        support::block_on(async {
            let ctx = Ctx::host();
            let directory = TestDirectory::new(&ctx);
            let files = NativeFs::new(&directory.0).expect("open the registry");
            let registry = Arc::new(FileHostRegistry::new(&ctx, files.clone()));
            let limits = SandboxLimits::default();
            let credentials = Arc::new(FileHostCredentials::new(files, &limits));
            let mut transport = Transport::default();
            let mut registrations = Vec::new();
            for (name, seed) in [("darktower", 41_u8), ("lab", 42)] {
                let (host_ctx, _clock) = support::ctx(seed.into());
                let (manager, _store) = support::simple_manager(
                    host_ctx,
                    Arc::new(SimDriver::new(DriverId::Docker)),
                    Arc::new(ScriptedSlave::new()),
                );
                let url = format!("https://{name}.example.invalid");
                let access_token = format!("{name}-token");
                let identity = HostIdentity::new([seed; 32]);
                transport.hosts.insert(
                    url.clone(),
                    (
                        access_token.clone(),
                        HostSession {
                            identity: identity.clone(),
                            probe: ProbeResponse {
                                reports: Vec::new(),
                                host_identity: Some(identity),
                                guest_arch: None,
                            },
                            provider: Arc::new(manager),
                        },
                    ),
                );
                let credential = credentials
                    .store(&ctx, &Secret::new(access_token))
                    .await
                    .expect("save the host token");
                registrations.push(HostRegistration {
                    name: name.parse().expect("valid host name"),
                    endpoint: HostEndpoint::Cloudflare { url },
                    credential,
                });
            }
            let transport = Arc::new(transport);
            ctx.store(NamedHostServices {
                registry,
                credentials,
                transport: transport.clone(),
            });
            let client = NamedHostClient::from_ctx(&ctx).expect("build the client");
            let name = "build".parse::<SlaveName>().expect("valid sandbox name");
            let mut created = Vec::new();
            for registration in registrations {
                let host = registration.name.clone();
                client
                    .register(registration, None)
                    .await
                    .expect("register host");
                let sandbox = client
                    .create(host.clone(), name.clone(), spec())
                    .await
                    .expect("create named sandbox");
                created.push((host, sandbox.id().clone()));
            }
            let [(_, first), (lab, second)] = created.as_slice() else {
                panic!("both hosts must start a sandbox");
            };
            assert_ne!(first, second);

            let restarted = Ctx::host();
            let files = NativeFs::new(&directory.0).expect("reopen the registry");
            restarted.store(NamedHostServices {
                registry: Arc::new(FileHostRegistry::new(&restarted, files.clone())),
                credentials: Arc::new(FileHostCredentials::new(files, &limits)),
                transport: transport.clone(),
            });
            let client = NamedHostClient::from_ctx(&restarted).expect("restart the client");
            let attempts = transport.attempts.load(Ordering::Relaxed);
            let result = client.lookup(None, &name).await;
            assert!(matches!(
                result,
                Err(NamedHostError::AmbiguousSandbox { .. })
            ));
            assert_eq!(transport.attempts.load(Ordering::Relaxed), attempts);
            let selected = client
                .lookup(Some(lab), &name)
                .await
                .expect("find the lab sandbox");
            assert_eq!(selected.id(), second);
            assert_eq!(transport.attempts.load(Ordering::Relaxed), attempts + 1);
        });
    }
}
