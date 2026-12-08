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
