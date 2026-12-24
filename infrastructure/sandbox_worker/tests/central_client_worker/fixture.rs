//! Test-only Worker for the central client contract. See the named workload guide.

use std::collections::BTreeMap;
use std::sync::{Arc, OnceLock};

use foundation_compact::{Instant, SendWrapper};
use foundation_context::env::{Timer, TimerFuture};
use foundation_context::Ctx;
use foundation_core::valtron::{initialize_pool, PoolGuard};
use foundation_db::core::do_sql::{DoSql, WorkerDoSql};
use foundation_sandbox::host_client::{
    DatabaseHostCredentials, DatabaseHostRegistry, HostCredentialStore, HostEndpoint, HostIdentity,
    HostRegistration, HostRegistry, HostSession, HostTransport, NamedHostClient, NamedHostError,
    NamedHostServices,
};
use foundation_sandbox::shared::control::testing::{
    in_memory_connector, spec, CountingStore, ScriptedSlave, SimDriver,
};
use foundation_sandbox::shared::control::{ManagerConfig, SandboxManager};
use foundation_sandbox::shared::ids::{DriverId, SlaveName};
use foundation_sandbox::shared::limits::SandboxLimits;
use foundation_sandbox::shared::personal_host::PersonalHostKey;
use foundation_sandbox::shared::rpc::messages::ProbeResponse;
use foundation_sandbox::shared::Secret;
use serde_json::json;
use worker::{DurableObject, Env, Request, Response, State};

static POOL: OnceLock<PoolGuard> = OnceLock::new();

struct FixtureTimer;

impl Timer for FixtureTimer {
    fn sleep_until(&self, ctx: Ctx, deadline: Instant) -> TimerFuture {
        let wait = deadline.saturating_duration_since(ctx.clock().now());
        Box::pin(SendWrapper::new(
            async move { worker::Delay::from(wait).await },
        ))
    }
}

#[derive(Default)]
struct Transport(BTreeMap<String, (Secret, HostSession)>);

#[worker::async_trait::async_trait]
impl HostTransport for Transport {
    async fn local(&self) -> Result<HostSession, NamedHostError> {
        panic!("the central client above the test planes has no local sandbox")
    }

    async fn connect(
        &self,
        endpoint: &HostEndpoint,
        credential: Secret,
    ) -> Result<HostSession, NamedHostError> {
        let HostEndpoint::CloudflareToken { url, host } = endpoint else {
            panic!("the fixture uses scoped personal tokens");
        };
        let (expected, session) = &self.0[url];
        assert_eq!(&credential, expected);
        assert_eq!(session.probe.personal_host.as_ref(), Some(host));
        Ok(HostSession {
            identity: session.identity.clone(),
            probe: session.probe.clone(),
            provider: Arc::clone(&session.provider),
        })
    }
}

#[worker::durable_object]
pub struct CentralClientFixture {
    state: State,
}

impl DurableObject for CentralClientFixture {
    fn new(state: State, _env: Env) -> Self {
        Self { state }
    }

    async fn fetch(&self, _request: Request) -> worker::Result<Response> {
        run(self.state.storage().sql())
            .await
            .map_err(|error| worker::Error::RustError(error.to_string()))
    }
}

async fn run(sql: worker::SqlStorage) -> Result<Response, Box<dyn std::error::Error>> {
    console_error_panic_hook::set_once();
    POOL.get_or_init(|| initialize_pool(42, None));
    let ctx = Ctx::try_host()?;
    let env = foundation_core::env::wasm(&ctx)?.with_timer(Arc::new(FixtureTimer));
    ctx.store(env);

    verify_affected_rows(&WorkerDoSql::new(sql.clone())).await?;
    let registry = Arc::new(DatabaseHostRegistry::from_durable_object(sql.clone()).await?);
    let credentials = Arc::new(
        DatabaseHostCredentials::from_durable_object(sql, &SandboxLimits::default()).await?,
    );
    let mut transport = Transport::default();
    let mut planes = Vec::new();
    for (alias, owner, seed) in [
        ("first", "first@example.test", 61_u8),
        ("second", "second@example.test", 62),
    ] {
        let driver = Arc::new(SimDriver::new(DriverId::Docker));
        let slave = Arc::new(ScriptedSlave::new());
        slave.with_shutdown_exit(driver.substrate());
        let manager = SandboxManager::new(
            ctx.fork(),
            vec![driver.clone()],
            in_memory_connector(slave),
            Arc::new(CountingStore::new()),
            ManagerConfig::default(),
        );
        let host = PersonalHostKey::new(&"a".repeat(32), owner, "dev")?;
        let url = format!("https://{alias}.example.test");
        let token = format!("fixture-token-{seed}");
        let bound = Secret::new(json!({"host": host, "url": url, "token": token}).to_string());
        let reference = credentials
            .insert(&ctx, &bound)
            .await
            .map_err(|error| format!("insert the synthetic credential: {error}"))?;
        let identity = HostIdentity::new([seed; 32]);
        transport.0.insert(
            url.clone(),
            (
                Secret::new(token),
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
                name: alias.parse()?,
                endpoint: HostEndpoint::CloudflareToken { url, host },
                credential: reference,
            },
            identity,
            driver,
        ));
    }
    ctx.store(NamedHostServices {
        registry: registry.clone(),
        credentials,
        transport: Arc::new(transport),
    });
    let client = NamedHostClient::from_ctx(&ctx)?;
    for (registration, identity, _) in &planes {
        client
            .register(registration.clone(), Some(identity))
            .await?;
    }

    let (selected, identity, selected_driver) = &planes[1];
    let name: SlaveName = "build".parse()?;
    let sandbox = client
        .create(selected.name.clone(), name.clone(), spec())
        .await?;
    let routes = registry.routes(&name).await?;
    assert_eq!(routes.len(), 1);
    assert_eq!(routes[0].host, selected.name);
    assert_eq!(&routes[0].identity, identity);
    assert_eq!(&routes[0].id, sandbox.id());
    client.stop(Some(&selected.name), &name).await?;
    assert_eq!(registry.routes(&name).await?, Vec::new());
    Ok(Response::from_json(&json!({
        "registered": registry.hosts().await?.len(),
        "first_launches": planes[0].2.launch_calls(),
        "selected_launches": selected_driver.launch_calls(),
        "remaining_routes": registry.routes(&name).await?.len(),
    }))?)
}

async fn verify_affected_rows(sql: &WorkerDoSql) -> Result<(), Box<dyn std::error::Error>> {
    sql.execute(
        "CREATE TABLE affected_rows (name TEXT PRIMARY KEY, value INTEGER)",
        &[],
    )
    .await?;
    assert_eq!(
        sql.execute("INSERT INTO affected_rows VALUES ('a', 1)", &[])
            .await?,
        1,
        "one inserted row in an indexed table"
    );
    assert_eq!(
        sql.execute(
            "UPDATE affected_rows SET value = 2 WHERE name = 'missing'",
            &[]
        )
        .await?,
        0
    );
    assert_eq!(
        sql.execute("INSERT INTO affected_rows VALUES ('b', 1), ('c', 1)", &[])
            .await?,
        2
    );
    assert_eq!(
        sql.execute("UPDATE affected_rows SET value = 2", &[])
            .await?,
        3
    );
    Ok(())
}

#[worker::event(fetch)]
pub async fn fetch(
    request: Request,
    env: Env,
    _context: worker::Context,
) -> worker::Result<Response> {
    env.durable_object("CENTRAL")?
        .get_by_name("local-fixture")?
        .fetch_with_request(request)
        .await
}
