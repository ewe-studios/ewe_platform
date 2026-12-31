//! Executable specification for Story 00: Establish the platform owner.
//!
//! Covers all 8 scenarios from `00-establish-the-platform-owner.md` against the
//! real SQLite-backed [`SqlOwnershipService`].

use core::future::Future;
use core::ops::{Deref, DerefMut};
use std::sync::atomic::{AtomicU64, Ordering};

use ewe_specs::{scenario, specification, AsyncFixture};
use foundation_auth::fingerprint::public_fingerprint_hex;
use foundation_auth::ownership::{
    OwnershipEstablished, OwnershipService, SetupError, SetupStarted, SetupState, Token, UserId,
};

use super::protocol_drivers::SqlOwnershipProtocolDriver;
use super::valtron;

static SEED_COUNTER: AtomicU64 = AtomicU64::new(100);

fn next_seed() -> u64 {
    SEED_COUNTER.fetch_add(1, Ordering::Relaxed)
}

/// DSL state for Story 00 platform ownership scenarios.
pub struct OwnershipDsl {
    driver: SqlOwnershipProtocolDriver,
    lee: UserId,
    jo: UserId,
    last_start: Option<Result<SetupStarted, SetupError>>,
    last_claim: Option<Result<OwnershipEstablished, SetupError>>,
    concurrent_results: Option<(
        Result<OwnershipEstablished, SetupError>,
        Result<OwnershipEstablished, SetupError>,
    )>,
    lee_token: Option<Token>,
    jo_token: Option<Token>,
}

/// Async fixture for Story 00 executable specification.
pub struct SqlOwnershipFixture {
    dsl: OwnershipDsl,
}

impl AsyncFixture for SqlOwnershipFixture {
    type ProtocolDriver = OwnershipDsl;

    async fn setup() -> Self {
        let seed = next_seed();
        let driver = SqlOwnershipProtocolDriver::setup(seed).await;
        let dsl = OwnershipDsl {
            driver,
            lee: UserId::new(&format!("lee-{seed}")),
            jo: UserId::new(&format!("jo-{seed}")),
            last_start: None,
            last_claim: None,
            concurrent_results: None,
            lee_token: None,
            jo_token: None,
        };
        Self { dsl }
    }

    fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
        &mut self.dsl
    }

    fn shutdown(self) -> impl Future<Output = ()> {
        core::future::ready(())
    }
}

/// Executable specification for Story 00.
pub struct OwnershipSpec<'a> {
    dsl: &'a mut OwnershipDsl,
}

impl Deref for OwnershipSpec<'_> {
    type Target = OwnershipDsl;

    fn deref(&self) -> &Self::Target {
        self.dsl
    }
}

impl DerefMut for OwnershipSpec<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.dsl
    }
}

impl OwnershipDsl {
    async fn given_platform_ready_with_no_owner(&self) {
        let state = self.driver.read_ownership().await;
        assert_eq!(state.state, SetupState::Open);
        assert_eq!(state.owner, None);
        assert_eq!(state.tenant_count, 0);
    }

    async fn given_actor_holds_valid_setup_token(&mut self, actor: &UserId) -> Token {
        let secret = self.driver.startup_secret.clone();
        let started = self
            .driver
            .start_setup(actor, &secret)
            .await
            .expect("start setup with valid secret");
        let mail_token = self
            .driver
            .email_stub
            .last_setup_token()
            .expect("setup email must carry token");
        assert_eq!(started.token.as_str(), mail_token);
        started.token
    }

    async fn given_lee_is_owner(&mut self) {
        let lee = self.lee.clone();
        let token = self.given_actor_holds_valid_setup_token(&lee).await;
        self.driver
            .establish_owner(&lee, &token)
            .await
            .expect("lee becomes owner");
    }

    async fn when_actor_starts_setup_with_correct_secret(&mut self, actor: &UserId) {
        let secret = self.driver.startup_secret.clone();
        self.last_start = Some(self.driver.start_setup(actor, &secret).await);
    }

    async fn when_actor_starts_setup_with_incorrect_secret(&mut self, actor: &UserId) {
        self.last_start = Some(self.driver.start_setup(actor, "wrong-setup-secret").await);
    }

    async fn when_actor_starts_setup_against_unconfirmed_storage(&mut self, actor: &UserId) {
        let svc = self.driver.unavailable_service();
        assert_eq!(svc.read_ownership().await.state, SetupState::Unknown);
        let secret = self.driver.startup_secret.clone();
        self.last_start = Some(svc.start_setup(actor.clone(), &secret).await);
    }

    async fn when_actor_claims_ownership(&mut self, actor: &UserId, token: &Token) {
        self.last_claim = Some(self.driver.establish_owner(actor, token).await);
    }

    async fn when_lee_and_jo_claim_ownership_concurrently(&mut self) {
        let lee_tok = self.lee_token.clone().expect("lee token");
        let jo_tok = self.jo_token.clone().expect("jo token");
        let svc_a = self.driver.service();
        let svc_b = self.driver.service();
        let lee = self.lee.clone();
        let jo = self.jo.clone();
        let (res_lee, res_jo) = futures_util::future::join(
            svc_a.establish_owner(lee, &lee_tok),
            svc_b.establish_owner(jo, &jo_tok),
        )
        .await;
        self.concurrent_results = Some((res_lee, res_jo));
    }
}

#[specification(tests = ownership_cases, async_fixture)]
impl<'a> OwnershipSpec<'a> {
    pub(crate) fn new(fixture: &'a mut SqlOwnershipFixture) -> Self {
        Self {
            dsl: &mut fixture.dsl,
        }
    }

    /// Scenario 1: Correct secret starts mailbox verification.
    #[scenario]
    #[valtron::test]
    pub async fn correct_secret_starts_mailbox_verification(&mut self) {
        self.given_platform_ready_with_no_owner().await;
        let lee = self.lee.clone();
        self.when_actor_starts_setup_with_correct_secret(&lee).await;

        let started = self
            .last_start
            .as_ref()
            .expect("start result")
            .as_ref()
            .expect("setup must start");
        assert_eq!(started.recipient, self.driver.owner_email);
        assert_eq!(self.driver.email_stub.sent().len(), 1);
        assert_eq!(
            self.driver.email_stub.last_setup_token().as_deref(),
            Some(started.token.as_str())
        );
    }

    /// Scenario 2: Verified deployer becomes owner before any tenant exists.
    #[scenario]
    #[valtron::test]
    pub async fn verified_deployer_becomes_owner_before_any_tenant_exists(&mut self) {
        self.given_platform_ready_with_no_owner().await;
        let lee = self.lee.clone();
        let token = self.given_actor_holds_valid_setup_token(&lee).await;

        self.when_actor_claims_ownership(&lee, &token).await;

        let established = self
            .last_claim
            .as_ref()
            .expect("claim result")
            .as_ref()
            .expect("claim must succeed");
        assert_eq!(established.owner, lee);

        let ownership = self.driver.read_ownership().await;
        assert_eq!(ownership.state, SetupState::Closed);
        assert_eq!(ownership.owner, Some(lee));
        assert_eq!(ownership.tenant_count, 0);
    }

    /// Scenario 3: Incorrect secret leaves setup open.
    #[scenario]
    #[valtron::test]
    pub async fn incorrect_secret_leaves_setup_open(&mut self) {
        self.given_platform_ready_with_no_owner().await;
        let lee = self.lee.clone();
        self.when_actor_starts_setup_with_incorrect_secret(&lee)
            .await;

        assert_eq!(self.last_start, Some(Err(SetupError::IncorrectSecret)));
        assert_eq!(self.driver.email_stub.sent().len(), 0);

        let ownership = self.driver.read_ownership().await;
        assert_eq!(ownership.state, SetupState::Open);
        assert_eq!(ownership.owner, None);
    }

    /// Scenario 4: Incomplete verification leaves setup open.
    #[scenario]
    #[valtron::test]
    pub async fn incomplete_verification_leaves_setup_open(&mut self) {
        self.given_platform_ready_with_no_owner().await;
        let lee = self.lee.clone();
        let _token = self.given_actor_holds_valid_setup_token(&lee).await;

        let ownership = self.driver.read_ownership().await;
        assert_eq!(ownership.state, SetupState::Open);
        assert_eq!(ownership.owner, None);
    }

    /// Scenario 5: Existing owner blocks first-time setup.
    #[scenario]
    #[valtron::test]
    pub async fn existing_owner_blocks_first_time_setup(&mut self) {
        self.given_lee_is_owner().await;
        let jo = self.jo.clone();
        self.when_actor_starts_setup_with_correct_secret(&jo).await;

        assert_eq!(self.last_start, Some(Err(SetupError::OwnershipClosed)));
        let ownership = self.driver.read_ownership().await;
        assert_eq!(ownership.state, SetupState::Closed);
        assert_eq!(ownership.owner, Some(self.lee.clone()));
    }

    /// Scenario 6: Unconfirmed ownership blocks first-time setup.
    #[scenario]
    #[valtron::test]
    pub async fn unconfirmed_ownership_blocks_first_time_setup(&mut self) {
        let jo = self.jo.clone();
        self.when_actor_starts_setup_against_unconfirmed_storage(&jo)
            .await;

        assert_eq!(self.last_start, Some(Err(SetupError::OwnershipUnknown)));
        assert_eq!(self.driver.email_stub.sent().len(), 0);
    }

    /// Scenario 7: Concurrent claims establish one owner.
    #[scenario]
    #[valtron::test]
    pub async fn concurrent_claims_establish_one_owner(&mut self) {
        self.given_platform_ready_with_no_owner().await;
        let lee = self.lee.clone();
        let jo = self.jo.clone();
        self.lee_token = Some(self.given_actor_holds_valid_setup_token(&lee).await);
        self.jo_token = Some(self.given_actor_holds_valid_setup_token(&jo).await);

        self.when_lee_and_jo_claim_ownership_concurrently().await;

        let (res_lee, res_jo) = self
            .concurrent_results
            .as_ref()
            .expect("concurrent results");
        let (winner, loser_err) = match (res_lee, res_jo) {
            (Ok(ok), Err(err)) | (Err(err), Ok(ok)) => (ok.owner.clone(), err),
            other => panic!("expected exactly one winner and one failure, got {other:?}"),
        };
        assert_eq!(*loser_err, SetupError::OwnershipClosed);

        let ownership = self.driver.read_ownership().await;
        assert_eq!(ownership.state, SetupState::Closed);
        assert_eq!(ownership.owner, Some(winner));
    }

    /// Scenario 8: Setup stores no deployer secret or used flag.
    #[scenario]
    #[valtron::test]
    pub async fn setup_stores_no_deployer_secret_or_used_flag(&mut self) {
        self.given_platform_ready_with_no_owner().await;
        let lee = self.lee.clone();
        let token = self.given_actor_holds_valid_setup_token(&lee).await;
        self.when_actor_claims_ownership(&lee, &token).await;

        assert!(self.last_claim.as_ref().is_some_and(Result::is_ok));

        let dump = self.driver.dump_ownership_tables_text().await;
        let secret_hash = public_fingerprint_hex(self.driver.startup_secret.as_bytes());
        assert!(
            !dump.contains(&self.driver.startup_secret),
            "storage must not contain plaintext setup secret"
        );
        assert!(
            !dump.contains(&secret_hash),
            "storage must not contain setup secret hash"
        );
        assert!(
            !dump.to_ascii_lowercase().contains("setup_used"),
            "storage must not contain a separate used flag"
        );
    }
}

ownership_cases!(sql_ownership, SqlOwnershipFixture);
