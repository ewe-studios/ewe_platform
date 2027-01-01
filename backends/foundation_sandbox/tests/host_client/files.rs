use std::path::PathBuf;

use foundation_context::Ctx;
use foundation_nativeapis::native::vfs::NativeFs;
use foundation_sandbox::host_client::{
    FileHostCredentials, FileHostRegistry, HostCredentialStore, HostCredentials, HostEndpoint,
    HostRegistration, HostRegistry, RegisteredHost,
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
        let old_root = directory.0.join(".config/ewe-sandbox");
        std::fs::create_dir_all(&old_root).expect("create the existing registry root");
        let files = NativeFs::new(&old_root).expect("open the existing registry directory");
        let limits = SandboxLimits::default();
        let credentials = FileHostCredentials::new(files.clone(), &limits);
        let token = Secret::new("saved-host-credential");
        let reference = credentials
            .store(&ctx, &token)
            .await
            .expect("save the host credential");
        let host = RegisteredHost {
            registration: HostRegistration {
                name: route.host.clone(),
                endpoint: HostEndpoint::WireGuard {
                    address: "tower.example.net".to_string(),
                    port: 51_820,
                },
                credential: reference,
            },
            identity: route.identity.clone(),
        };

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

        let paths = foundation_sandbox::native::host::SandboxPaths::discover(
            &foundation_sandbox::native::host::host_file_system()
                .expect("open the test filesystem"),
            |name| match name {
                "HOME" | "USERPROFILE" => Some(directory.0.display().to_string()),
                _ => None,
            },
        );
        assert_eq!(paths.registry, old_root);
        assert!(!paths.root.exists(), "no extra registry or credential copy");
        let files = NativeFs::new(&paths.registry).expect("reopen the existing registry");
        let registry = FileHostRegistry::new(&ctx, files.clone());
        let saved = FileHostCredentials::new(files, &limits)
            .read(&host.registration.credential)
            .await
            .expect("read the saved host credential");
        assert_eq!(saved, token);
        let records = registry.routes(&route.name).await.expect("read routes");
        assert_eq!(registry.host(&route.host).await.expect("read host"), host);
        assert_eq!(records, vec![route]);
    });
}

#[cfg(feature = "native-lan")]
#[test]
fn invalid_https_trust_records_no_host_or_credential() {
    use foundation_sandbox::host_client::{
        register_native_https_host, NamedHostError, NativeHttpsRegistration,
    };

    crate::pool::block_on(async {
        let ctx = Ctx::host();
        let directory = TestDirectory::new(&ctx);
        let files = NativeFs::new(&directory.0).expect("open the test registry directory");
        for ca_pem in [
            "",
            "-----BEGIN PRIVATE KEY-----\nAA==\n-----END PRIVATE KEY-----",
        ] {
            let request = NativeHttpsRegistration {
                name: "dark-tower".parse().expect("valid host"),
                endpoint: "https://127.0.0.1:1".to_string(),
                ca_pem: ca_pem.to_string(),
                token: Secret::new("fixture-token"),
            };
            let error = register_native_https_host(
                ctx.clone(),
                files.clone(),
                request,
                SandboxLimits::default(),
            )
            .await
            .expect_err("refuse invalid trust information");
            assert!(matches!(error, NamedHostError::TransportFailure { .. }));
        }
        assert!(!directory.0.join("sandbox-hosts/registry.toml").exists());
        assert!(!directory.0.join("sandbox-host-credentials").exists());
    });
}

#[cfg(feature = "native-lan")]
#[test]
fn invalid_enrollment_saves_no_registration_or_key() {
    use std::time::Duration;

    use foundation_auth::secret::{SecretDomain, SecretIssuer, SecretRequest, SigningKey};
    use foundation_sandbox::host_client::{enroll_native_https_host, NamedHostError};

    crate::pool::block_on(async {
        let ctx = Ctx::host();
        ctx.store(foundation_core::env::system(&ctx).expect("construct the host effects"));
        let directory = TestDirectory::new(&ctx);
        let files = NativeFs::new(&directory.0).expect("open the test registry directory");
        let issuer = SecretIssuer::new(
            SecretDomain("ewe.sandbox.enroll"),
            SigningKey::generate_ed25519(&ctx, None).expect("make an issuer"),
            ctx.clone(),
            Duration::from_secs(60),
        );
        let mut request = SecretRequest::enroll(Duration::from_secs(30))
            .with_max_uses(1)
            .with_subject(format!("{}.{}", "1".repeat(64), "2".repeat(64)));
        request.audience = Some("https://127.0.0.1:1".to_string());
        let valid = issuer.issue(&request).expect("sign the fixture").encode();
        let mut altered = valid.to_string();
        let offset = altered.len() / 2;
        let replacement = if altered.as_bytes()[offset] == b'a' {
            "b"
        } else {
            "a"
        };
        altered.replace_range(offset..=offset, replacement);
        let expired = issuer
            .issue(&request.with_not_before(1))
            .expect("sign the expired fixture")
            .encode();

        for invitation in [altered.as_str(), expired.as_str()] {
            let error = enroll_native_https_host(
                ctx.clone(),
                files.clone(),
                "dark-tower".parse().expect("valid host name"),
                invitation,
                SandboxLimits::default(),
            )
            .await
            .expect_err("refuse the invitation before dialing");
            assert!(matches!(error, NamedHostError::InvalidEnrollmentInvitation));
        }
        assert!(!directory.0.join("sandbox-hosts/registry.toml").exists());
        assert!(!directory.0.join("sandbox-host-credentials").exists());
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
        assert_eq!(stored, token);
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
            let (HostEndpoint::CloudflareToken { url, .. }
            | HostEndpoint::CloudflarePersonal { url, .. }) = endpoint
            else {
                panic!("the registered hosts use HTTPS");
            };
            let (expected_token, session) = &self.hosts[url];
            assert_eq!(token, Secret::new(expected_token.clone()));
            Ok(HostSession {
                identity: session.identity.clone(),
                probe: session.probe.clone(),
                provider: Arc::clone(&session.provider),
            })
        }
    }

    /// The [central client fixture](../../docs/guides/hosts/how-to-deploy-a-remote-workload.md#check-the-central-worker-client-contract-locally) uses separate host stores.
    #[cfg(feature = "host-registry-db-tests")]
    #[test]
    fn injected_central_client_stores_select_the_registered_plane() {
        use foundation_db::SqliteDoSql;
        use foundation_sandbox::host_client::{
            DatabaseHostCredentials, DatabaseHostRegistry, HostCredentialStore, HostRegistry,
        };
        use foundation_sandbox::shared::personal_host::PersonalHostKey;

        let _serial = support::serial();
        support::block_on(async {
            let ctx = Ctx::host();
            let registry_db = Arc::new(SqliteDoSql::in_memory(ctx.clone()).await.unwrap());
            let credential_db = Arc::new(SqliteDoSql::in_memory(ctx.clone()).await.unwrap());
            let registry = Arc::new(DatabaseHostRegistry::open(registry_db).await.unwrap());
            let credentials = Arc::new(
                DatabaseHostCredentials::open(credential_db, &SandboxLimits::default())
                    .await
                    .unwrap(),
            );
            let mut transport = Transport::default();
            let mut planes = Vec::new();
            for (alias, owner, seed) in [
                ("first", "first@example.test", 61_u8),
                ("second", "second@example.test", 62_u8),
            ] {
                let (host_ctx, _clock) = support::ctx(u64::from(seed));
                let driver = Arc::new(SimDriver::new(DriverId::Docker));
                let slave = Arc::new(ScriptedSlave::new());
                slave.with_shutdown_exit(driver.substrate());
                let (manager, _store) = support::simple_manager(host_ctx, driver.clone(), slave);
                let host = PersonalHostKey::new(&"a".repeat(32), owner, "dev").unwrap();
                let url = format!("https://{alias}.example.test");
                let token = format!("fixture-token-{seed}");
                let bound = Secret::new(
                    serde_json::json!({"host": host, "url": url, "token": token}).to_string(),
                );
                let reference = credentials.insert(&ctx, &bound).await.unwrap();
                let identity = HostIdentity::new([seed; 32]);
                transport.hosts.insert(
                    url.clone(),
                    (
                        token,
                        HostSession {
                            identity: identity.clone(),
                            probe: ProbeResponse {
                                reports: Vec::new(),
                                host_identity: Some(identity.clone()),
                                personal_host: Some(host.clone()),
                                guest_arch: None,
                                workload_capabilities: None,
                            },
                            provider: Arc::new(manager),
                        },
                    ),
                );
                planes.push((
                    HostRegistration {
                        name: alias.parse().unwrap(),
                        endpoint: HostEndpoint::CloudflareToken { url, host },
                        credential: reference,
                    },
                    identity,
                    driver,
                ));
            }
            let transport = Arc::new(transport);
            ctx.store(NamedHostServices {
                registry: registry.clone(),
                credentials,
                transport: transport.clone(),
            });
            let client = NamedHostClient::from_ctx(&ctx).unwrap();
            for (registration, identity, _) in &planes {
                client
                    .register(registration.clone(), Some(identity))
                    .await
                    .unwrap();
            }
            let (selected, selected_identity, selected_driver) = &planes[1];
            let saved = client.registration(&selected.name).await.unwrap();
            let verified = client.inspect_registration(&saved).await.unwrap();
            assert_eq!(verified.host_identity.as_ref(), Some(selected_identity));
            let name: SlaveName = "build".parse().unwrap();
            let sandbox = client
                .create(selected.name.clone(), name.clone(), spec())
                .await
                .unwrap();
            assert_eq!(transport.attempts.load(Ordering::SeqCst), 4);
            assert_eq!(planes[0].2.launch_calls(), 0);
            assert_eq!(selected_driver.launch_calls(), 1);
            let routes = registry.routes(&name).await.unwrap();
            assert_eq!(routes.len(), 1);
            assert_eq!(routes[0].host, selected.name);
            assert_eq!(&routes[0].identity, selected_identity);
            assert_eq!(&routes[0].id, sandbox.id());
            client.stop(Some(&selected.name), &name).await.unwrap();
            assert_eq!(registry.routes(&name).await.unwrap(), Vec::new());
        });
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
                let key = foundation_sandbox::shared::personal_host::PersonalHostKey::new(
                    "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
                    "owner@example.test",
                    name,
                )
                .unwrap();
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
                                personal_host: Some(key.clone()),
                                guest_arch: None,
                                workload_capabilities: None,
                            },
                            provider: Arc::new(manager),
                        },
                    ),
                );
                let registered = Secret::new(
                    serde_json::json!({"host":key,"url":url,"token":access_token}).to_string(),
                );
                let credential = credentials
                    .store(&ctx, &registered)
                    .await
                    .expect("save the host token");
                registrations.push(HostRegistration {
                    name: name.parse().expect("valid host name"),
                    endpoint: HostEndpoint::CloudflareToken { url, host: key },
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

            let client = restart_named_client(&directory, &limits, transport.clone());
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
    fn restart_named_client(
        directory: &TestDirectory,
        limits: &SandboxLimits,
        transport: Arc<Transport>,
    ) -> NamedHostClient {
        let restarted = Ctx::host();
        let files = NativeFs::new(&directory.0).expect("reopen the registry");
        restarted.store(NamedHostServices {
            registry: Arc::new(FileHostRegistry::new(&restarted, files.clone())),
            credentials: Arc::new(FileHostCredentials::new(files, limits)),
            transport,
        });
        NamedHostClient::from_ctx(&restarted).expect("restart the client")
    }

    struct SessionTokens;
    #[async_trait::async_trait]
    impl foundation_sandbox::host_client::HostCredentials for SessionTokens {
        async fn read(&self, _: &str) -> Result<Secret, NamedHostError> {
            panic!("select the verified endpoint before resolving the token")
        }
        async fn read_for(
            &self,
            endpoint: &HostEndpoint,
            reference: &str,
        ) -> Result<Secret, NamedHostError> {
            let HostEndpoint::CloudflarePersonal { session, .. } = endpoint else {
                panic!("expected a personal host")
            };
            assert_eq!(reference, session.signed_in_email);
            Ok(Secret::new(reference))
        }
    }

    fn owner_client(ctx: &Ctx, email: &str) -> NamedHostClient {
        let scope = ctx.fork();
        scope.store(foundation_sandbox::host_client::PersonalHostSelection {
            owner: Some(email.to_owned()),
            signed_in: Some(email.to_owned()),
        });
        NamedHostClient::from_ctx(&scope).unwrap()
    }

    async fn create_named_sandbox(
        client: &NamedHostClient,
        host: &foundation_sandbox::host_client::HostName,
        sandbox: &SlaveName,
    ) -> foundation_sandbox::shared::control::SandboxHandle {
        client
            .create(host.clone(), sandbox.clone(), spec())
            .await
            .expect("create the named test sandbox")
    }

    #[test]
    fn saved_aliases_route_equal_sandbox_names_to_independent_workers() {
        use foundation_sandbox::host_client::{HostName, HostRegistry, RegisteredHost};
        use foundation_sandbox::shared::personal_host::{PersonalHostKey, PersonalHostSession};
        let _serial = support::serial();
        support::block_on(async {
            let ctx = Ctx::host();
            let directory = TestDirectory::new(&ctx);
            let registry = Arc::new(FileHostRegistry::new(
                &ctx,
                NativeFs::new(&directory.0).unwrap(),
            ));
            let mut transport = Transport::default();
            let alice_alias: HostName = "alice-lab".parse().unwrap();
            let bob_alias: HostName = "bob-lab".parse().unwrap();
            let mismatched_alias: HostName = "other-lab".parse().unwrap();
            let sandbox = "build".parse::<SlaveName>().unwrap();
            let account = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
            let alice_email = "alice@example.test";
            let bob_email = "bob@example.test";
            for (owner, reported_owner, plane, seed, alias) in [
                (alice_email, alice_email, "lab", 41u8, &alice_alias),
                (bob_email, bob_email, "lab", 42, &bob_alias),
                (alice_email, bob_email, "other", 43, &mismatched_alias),
            ] {
                let (host_ctx, _clock) = support::ctx(seed.into());
                let driver = Arc::new(SimDriver::new(DriverId::Docker));
                let slave = Arc::new(ScriptedSlave::new());
                slave.with_shutdown_exit(driver.substrate());
                let (manager, _store) = support::simple_manager(host_ctx, driver, slave);
                let url = format!("https://lab-{seed}.example");
                let identity = HostIdentity::new([seed; 32]);
                let endpoint = HostEndpoint::CloudflarePersonal {
                    url: url.clone(),
                    session: PersonalHostSession {
                        host: PersonalHostKey::new(account, owner, plane).unwrap(),
                        signed_in_email: owner.into(),
                        audience: format!("aud-{seed}"),
                        application: format!("app-{seed}"),
                    },
                };
                registry
                    .insert_host(RegisteredHost {
                        registration: HostRegistration {
                            name: alias.clone(),
                            endpoint,
                            credential: owner.into(),
                        },
                        identity: identity.clone(),
                    })
                    .await
                    .unwrap();
                transport.hosts.insert(
                    url,
                    (
                        owner.into(),
                        HostSession {
                            identity: identity.clone(),
                            probe: ProbeResponse {
                                reports: vec![],
                                host_identity: Some(identity),
                                personal_host: Some(
                                    PersonalHostKey::new(account, reported_owner, plane).unwrap(),
                                ),
                                guest_arch: None,
                                workload_capabilities: None,
                            },
                            provider: Arc::new(manager),
                        },
                    ),
                );
            }
            ctx.store(NamedHostServices {
                registry,
                transport: Arc::new(transport),
                credentials: Arc::new(SessionTokens),
            });
            let alice = owner_client(&ctx, alice_email);
            let bob = owner_client(&ctx, bob_email);
            let first = create_named_sandbox(&alice, &alice_alias, &sandbox).await;
            let second = create_named_sandbox(&bob, &bob_alias, &sandbox).await;
            assert_ne!(first.id(), second.id());
            assert!(matches!(
                alice.inspect(&bob_alias).await,
                Err(NamedHostError::UnknownHost { .. })
            ));
            assert!(matches!(
                alice.create(mismatched_alias.clone(), sandbox.clone(), spec()).await,
                Err(NamedHostError::HostIdentityChanged { name }) if name == mismatched_alias
            ));

            assert_eq!(alice.list(&alice_alias).await.unwrap().len(), 1);
            assert_eq!(bob.list(&bob_alias).await.unwrap().len(), 1);
            assert_eq!(alice.lookup(None, &sandbox).await.unwrap().id(), first.id());
            assert_eq!(bob.lookup(None, &sandbox).await.unwrap().id(), second.id());
            alice.stop(Some(&alice_alias), &sandbox).await.unwrap();
            assert_eq!(bob.list(&bob_alias).await.unwrap().len(), 1);
            assert!(matches!(
                alice.lookup(None, &sandbox).await,
                Err(NamedHostError::UnknownSandbox { .. })
            ));
            assert_eq!(bob.lookup(None, &sandbox).await.unwrap().id(), second.id());
        });
    }
}

#[cfg(windows)]
#[test]
fn the_private_store_rejects_a_file_with_inherited_permissions() {
    use foundation_nativeapis::shared::vfs::{AsyncVfsFile, AsyncVfsFileSystem};
    use foundation_sandbox::host_client::NamedHostError;

    crate::pool::block_on(async {
        let ctx = Ctx::host();
        let directory = TestDirectory::new(&ctx);
        let files = NativeFs::new(&directory.0).expect("open credential directory");
        let limits = SandboxLimits::default();
        let store = FileHostCredentials::new(files.clone(), &limits);
        let reference = store
            .store(&ctx, &Secret::new("fixture-value"))
            .await
            .expect("save private fixture");
        store
            .remove(&reference)
            .await
            .expect("remove private fixture");
        let path = format!("/sandbox-host-credentials/{reference}");
        let inherited = files
            .create_async(path, 0o644)
            .await
            .expect("create an inherited file");
        assert_eq!(
            inherited
                .write_at_async(b"fixture-value".to_vec(), 0)
                .await
                .unwrap(),
            13
        );
        drop(inherited);
        assert!(matches!(
            store.read(&reference).await,
            Err(NamedHostError::CredentialFailure)
        ));
    });
}

#[test]
fn stale_credential_updates_preserve_the_latest_native_sign_in() {
    use foundation_sandbox::host_client::{HostCredentialStore, NamedHostError};
    crate::pool::block_on(async {
        let ctx = Ctx::host();
        let directory = TestDirectory::new(&ctx);
        let files = NativeFs::new(&directory.0).expect("open credential directory");
        let private = FileHostCredentials::new(files, &SandboxLimits::default());
        let original = Secret::new("first sign-in");
        let next = Secret::new("renewed sign-in");
        let reference = private.insert(&ctx, &original).await.expect("save");
        private
            .replace_if_current(&ctx, &reference, &original, &next)
            .await
            .expect("renew");
        assert!(matches!(
            private.remove_if_current(&ctx, &reference, &original).await,
            Err(NamedHostError::CredentialChanged)
        ));
        assert!(matches!(
            private
                .replace_if_current(&ctx, &reference, &original, &original)
                .await,
            Err(NamedHostError::CredentialChanged)
        ));
        assert_eq!(private.read(&reference).await.expect("read"), next);
        private
            .remove_if_current(&ctx, &reference, &next)
            .await
            .expect("remove");
        assert!(private.read(&reference).await.is_err());
    });
}

#[test]
fn the_file_stores_match_the_shared_contract() {
    crate::pool::block_on(async {
        let ctx = Ctx::host();
        let directory = TestDirectory::new(&ctx);
        let files = NativeFs::new(&directory.0).expect("open the test registry directory");
        let registry = FileHostRegistry::new(&ctx, files.clone());
        let credentials = FileHostCredentials::new(files, &SandboxLimits::default());
        super::contract::host_contract(&ctx, &registry, &credentials).await;
    });
}

#[test]
fn an_obsolete_digest_does_not_open_its_registration_file() {
    use foundation_sandbox::shared::personal_host::PersonalHostKey;
    crate::pool::block_on(async {
        let ctx = Ctx::host();
        let directory = TestDirectory::new(&ctx);
        let registry_root = directory.0.join("sandbox-hosts");
        let old_digest = "b".repeat(64);
        let old_root = registry_root.join(&old_digest);
        std::fs::create_dir_all(&old_root).unwrap();
        let invalid = b"this registration must never be read";
        std::fs::write(old_root.join("registrations.toml"), invalid).unwrap();
        let old_index = format!("personal = [\"{old_digest}\"]\nhosts = []\nroutes = []\n");
        std::fs::write(registry_root.join("registry.toml"), &old_index).unwrap();
        let files = NativeFs::new(&directory.0).unwrap();
        let registry = FileHostRegistry::new(&ctx, files);
        let key = PersonalHostKey::new(
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "alice@example.test",
            "lab",
        )
        .unwrap();
        assert_eq!(registry.personal_hosts(&key).await.unwrap().len(), 0);
        assert_eq!(registry.hosts().await.unwrap().len(), 0);
        assert_eq!(
            std::fs::read_to_string(registry_root.join("registry.toml")).unwrap(),
            old_index
        );
        assert_eq!(
            std::fs::read(old_root.join("registrations.toml")).unwrap(),
            invalid
        );
    });
}

#[test]
fn restarted_client_preserves_obsolete_and_unrelated_host_records() {
    use foundation_sandbox::host_client::HostIdentity;
    use foundation_sandbox::shared::personal_host::PersonalHostKey;

    crate::pool::block_on(async {
        let ctx = Ctx::host();
        let directory = TestDirectory::new(&ctx);
        let registry = FileHostRegistry::new(&ctx, NativeFs::new(&directory.0).unwrap());
        let local_identity = registry.local_identity(&ctx).await.unwrap();
        let remote = RegisteredHost {
            registration: HostRegistration {
                name: "remote".parse().unwrap(),
                endpoint: HostEndpoint::WireGuard {
                    address: "tower.example.test".into(),
                    port: 51_820,
                },
                credential: "remote-key".into(),
            },
            identity: HostIdentity::new([4; 32]),
        };
        let current = RegisteredHost {
            registration: HostRegistration {
                name: "current".parse().unwrap(),
                endpoint: HostEndpoint::CloudflareToken {
                    url: "https://current.example.test".into(),
                    host: PersonalHostKey::new(&"a".repeat(32), "owner@example.test", "dev")
                        .unwrap(),
                },
                credential: "current-key".into(),
            },
            identity: HostIdentity::new([5; 32]),
        };
        registry.insert_host(remote.clone()).await.unwrap();
        registry.insert_host(current.clone()).await.unwrap();
        drop(registry);

        let root = directory.0.join("sandbox-hosts");
        let index = root.join("registry.toml");
        let old_digest = "b".repeat(64);
        let old_directory = root.join(&old_digest);
        std::fs::create_dir(&old_directory).unwrap();
        let old = old_directory.join("registrations.toml");
        let obsolete = b"old personal registration for dev";
        std::fs::write(&old, obsolete).unwrap();
        let mut record: toml::Value =
            toml::from_str(&std::fs::read_to_string(&index).unwrap()).unwrap();
        record.as_table_mut().unwrap().insert(
            "personal".into(),
            toml::Value::Array(vec![toml::Value::String(old_digest)]),
        );
        let index_bytes = toml::to_string(&record).unwrap();
        std::fs::write(&index, &index_bytes).unwrap();

        let restarted_ctx = Ctx::host();
        let restarted = FileHostRegistry::new(&restarted_ctx, NativeFs::new(&directory.0).unwrap());
        assert_eq!(
            restarted.existing_local_identity().await.unwrap(),
            Some(local_identity)
        );
        assert_eq!(
            restarted.host(&remote.registration.name).await.unwrap(),
            remote
        );
        assert_eq!(
            restarted.host(&current.registration.name).await.unwrap(),
            current
        );
        assert_eq!(restarted.hosts().await.unwrap().len(), 2);
        assert_eq!(std::fs::read_to_string(index).unwrap(), index_bytes);
        assert_eq!(std::fs::read(old).unwrap(), obsolete);
    });
}

#[test]
fn personal_token_cannot_cross_account_or_endpoint() {
    use foundation_sandbox::host_client::NamedHostError;
    use foundation_sandbox::shared::personal_host::PersonalHostKey;
    crate::pool::block_on(async {
        let ctx = Ctx::host();
        let directory = TestDirectory::new(&ctx);
        let files = NativeFs::new(&directory.0).unwrap();
        let credentials = FileHostCredentials::new(files, &SandboxLimits::default());
        let host = PersonalHostKey::new(
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "alice@example.test",
            "dev",
        )
        .unwrap();
        let other = PersonalHostKey::new(
            "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
            "alice@example.test",
            "dev",
        )
        .unwrap();
        let url = "https://dev.example.test";
        let token = Secret::new("fixture-token");
        let registered = Secret::new(
            serde_json::json!({ "host": host, "url": url, "token": token }).to_string(),
        );
        let reference = credentials.insert(&ctx, &registered).await.unwrap();
        let endpoint = |host, url: &str| HostEndpoint::CloudflareToken {
            url: url.to_owned(),
            host,
        };
        let selected = endpoint(host.clone(), url);
        assert_eq!(
            credentials.read_for(&selected, &reference).await.unwrap(),
            token
        );
        for wrong in [
            endpoint(other, url),
            endpoint(host, "https://another.example.test"),
            HostEndpoint::Cloudflare {
                url: url.to_owned(),
            },
        ] {
            assert!(matches!(
                credentials.read_for(&wrong, &reference).await,
                Err(NamedHostError::CredentialFailure)
            ));
        }
        assert_eq!(credentials.read(&reference).await.unwrap(), registered);
    });
}
