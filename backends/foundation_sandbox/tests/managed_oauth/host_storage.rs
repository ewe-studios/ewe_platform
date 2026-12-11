use super::*;
use foundation_sandbox::host_client::personal_access::ManagedAccessCredentials;
use foundation_sandbox::host_client::{
    HostCredentialStore, HostCredentials, HostIdentity, HostName, HostRegistry, NamedHostError,
    RegisteredHost, SandboxRoute,
};
use foundation_sandbox::shared::ids::SlaveName;
use std::collections::HashMap;

#[derive(Default)]
struct Registry(Mutex<Vec<RegisteredHost>>);

#[async_trait::async_trait]
impl HostRegistry for Registry {
    async fn insert_host(&self, host: RegisteredHost) -> Result<(), NamedHostError> {
        self.0.lock().unwrap().push(host);
        Ok(())
    }
    async fn hosts(&self) -> Result<Vec<RegisteredHost>, NamedHostError> {
        Ok(self.0.lock().unwrap().clone())
    }
    async fn host(&self, name: &HostName) -> Result<RegisteredHost, NamedHostError> {
        self.0
            .lock()
            .unwrap()
            .iter()
            .find(|host| &host.registration.name == name)
            .cloned()
            .ok_or_else(|| NamedHostError::UnknownHost { name: name.clone() })
    }
    async fn routes(&self, _: &SlaveName) -> Result<Vec<SandboxRoute>, NamedHostError> {
        panic!("sign-in must not read sandbox routes")
    }
    async fn insert_route(&self, _: SandboxRoute) -> Result<(), NamedHostError> {
        panic!("sign-in must not insert a sandbox route")
    }
    async fn remove_route(&self, _: &SandboxRoute) -> Result<(), NamedHostError> {
        panic!("sign-in must not remove a sandbox route")
    }
}

#[derive(Default)]
struct Vault(Mutex<HashMap<String, Secret>>);
#[async_trait::async_trait]
impl HostCredentials for Vault {
    async fn read(&self, key: &str) -> Result<Secret, NamedHostError> {
        self.0
            .lock()
            .unwrap()
            .get(key)
            .cloned()
            .ok_or(NamedHostError::CredentialFailure)
    }
}
#[async_trait::async_trait]
impl HostCredentialStore for Vault {
    async fn insert(&self, _: &Ctx, value: &Secret) -> Result<String, NamedHostError> {
        let mut entries = self.0.lock().unwrap();
        let key = format!("vault/{}", entries.len());
        entries.insert(key.clone(), value.clone());
        Ok(key)
    }
    async fn replace_if_current(
        &self,
        _: &Ctx,
        key: &str,
        old: &Secret,
        new: &Secret,
    ) -> Result<(), NamedHostError> {
        let mut entries = self.0.lock().unwrap();
        if !entries.get(key).is_some_and(|v| v.expose() == old.expose()) {
            return Err(NamedHostError::CredentialChanged);
        }
        entries.insert(key.to_owned(), new.clone());
        Ok(())
    }
    async fn remove_if_current(
        &self,
        _: &Ctx,
        key: &str,
        old: &Secret,
    ) -> Result<(), NamedHostError> {
        let mut entries = self.0.lock().unwrap();
        if !entries.get(key).is_some_and(|v| v.expose() == old.expose()) {
            return Err(NamedHostError::CredentialChanged);
        }
        entries.remove(key);
        Ok(())
    }
}

#[test]
fn sign_in_and_renewal_use_the_supplied_host_registry_and_private_store() {
    futures::executor::block_on(async {
        let authority = Arc::new(Authority::default());
        let http = AccessClient::new(authority.clone(), 16 * 1024);
        let ctx = Ctx::with_seed(Arc::new(MonotonicClock::new()), 18);
        let grant = http
            .authorize(
                &ctx,
                ENDPOINT,
                Url::parse("https://client.example/callback").unwrap(),
                &Browser(authority.clone()),
            )
            .await
            .unwrap();
        let registry = Registry::default();
        let vault = Arc::new(Vault::default());
        let private = ManagedAccessCredentials::new(ctx.clone(), vault.clone(), http);
        let name = "personal".parse::<HostName>().unwrap();
        let record = private
            .register(
                &registry,
                name.clone(),
                ENDPOINT.to_owned(),
                HostIdentity::new([6; 32]),
                grant,
            )
            .await
            .unwrap();
        let key = &record.registration.credential;
        assert_eq!(key, "vault/0");
        private.refresh_host(&registry, &name).await.unwrap();
        assert_eq!(
            private
                .read_for(&record.registration.endpoint, key)
                .await
                .unwrap()
                .expose(),
            "oauth:second"
        );
        let latest = vault.read(key).await.unwrap();
        assert!(private.refresh_host(&registry, &name).await.is_err());
        assert_eq!(vault.read(key).await.unwrap().expose(), latest.expose());
        assert_eq!(registry.host(&name).await.unwrap(), record);
    });
}

#[test]
fn only_an_owner_uses_the_saved_access_grant_at_the_workers_grant_endpoint() {
    futures::executor::block_on(async {
        for is_owner in [false, true] {
            let authority = Arc::new(Authority {
                owner_session: is_owner,
                ..Authority::default()
            });
            let http = AccessClient::new(authority.clone(), 16 * 1024);
            let ctx = Ctx::with_seed(Arc::new(MonotonicClock::new()), 18);
            let grant = http
                .authorize(
                    &ctx,
                    ENDPOINT,
                    Url::parse("https://client.example/callback").unwrap(),
                    &Browser(authority.clone()),
                )
                .await
                .unwrap();
            let private = ManagedAccessCredentials::new(ctx, Arc::new(Vault::default()), http);
            let registry = Registry::default();
            let name = "personal".parse::<HostName>().unwrap();
            private
                .register(
                    &registry,
                    name.clone(),
                    ENDPOINT.to_owned(),
                    HostIdentity::new([6; 32]),
                    grant,
                )
                .await
                .unwrap();
            let result = private
                .grant_selected(&registry, &name, None, None, "New@example.test")
                .await;
            assert_eq!(result.is_ok(), is_owner, "{result:?}");
        }
    });
}
