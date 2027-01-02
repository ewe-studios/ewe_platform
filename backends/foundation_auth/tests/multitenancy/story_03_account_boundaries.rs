//! Executable specification for Story 03, Feature 01: Keep tenant accounts separate.
//!
//! Covers all 3 scenarios from `01-company-account-boundaries.md` against the
//! real SQLite + Cedar [`SqlAppAccessService`].

use core::future::Future;
use std::sync::atomic::{AtomicU64, Ordering};

use ewe_specs::{scenario, specification, AsyncFixture};
use foundation_auth::accept_company_invitation::AccessDecision;
use foundation_auth::company_account_boundaries::{App, BoundaryOutcome, BoundarySignInMethod};

use super::protocol_drivers::SqlAppSignInProtocolDriver;
use super::valtron;

static SEED_COUNTER: AtomicU64 = AtomicU64::new(350);

fn next_seed() -> u64 {
    SEED_COUNTER.fetch_add(1, Ordering::Relaxed)
}

/// Concrete protocol driver for Story 03 Feature 01.
pub struct AccountBoundariesProtocolDriver {
    inner: SqlAppSignInProtocolDriver,
    links_before: i64,
}

impl AccountBoundariesProtocolDriver {
    pub async fn setup(seed: u64) -> Self {
        Self {
            inner: SqlAppSignInProtocolDriver::setup(seed).await,
            links_before: 0,
        }
    }

    pub async fn sign_in_alex_to_acme(&self) {
        let sign_in = self
            .inner
            .boundary_sign_in(
                &self.inner.acme.clone(),
                &self.inner.alex_user.clone(),
                BoundarySignInMethod::LinkedPassword {
                    password: self.inner.alex_password.clone(),
                },
            )
            .await
            .expect("sign in acme");
        assert_eq!(
            sign_in,
            BoundaryOutcome::SignedIn(self.inner.alex_acme_account.clone())
        );
    }

    pub async fn register_unlinked_method_with_alex_email(&mut self) {
        self.links_before = self
            .inner
            .count_provider_links(&self.inner.alex_user.clone())
            .await;
        self.inner.identity_stub.register(
            "unlinked-same-email-code",
            "unlinked-foreign-subject",
            &self.inner.alex_email,
        );
    }

    pub async fn enter_beta_with_acme_sign_in(&self) -> AccessDecision {
        self.inner
            .enter_app(
                &self.inner.acme.clone(),
                &self.inner.alex_acme_account.id.clone(),
                App::Tenant(self.inner.beta.clone()),
            )
            .await
            .expect("enter beta")
    }

    pub async fn sign_in_acme_with_unlinked_method(&self) -> BoundaryOutcome {
        self.inner
            .boundary_sign_in(
                &self.inner.acme.clone(),
                &self.inner.alex_user.clone(),
                BoundarySignInMethod::UnlinkedGoogle {
                    auth_code: "unlinked-same-email-code".to_string(),
                },
            )
            .await
            .expect("boundary sign in")
    }

    pub async fn verify_no_new_provider_link(&self) -> bool {
        let after = self
            .inner
            .count_provider_links(&self.inner.alex_user.clone())
            .await;
        self.links_before == after
    }

    pub async fn enter_central_admin_with_acme_sign_in(&self) -> AccessDecision {
        self.inner
            .enter_app(
                &self.inner.acme.clone(),
                &self.inner.alex_acme_account.id.clone(),
                App::CentralAdministration,
            )
            .await
            .expect("enter central admin")
    }
}

/// DSL state for Story 03 Feature 01 scenarios.
pub struct AccountBoundariesDsl {
    driver: AccountBoundariesProtocolDriver,
    last_decision: Option<AccessDecision>,
    last_outcome: Option<BoundaryOutcome>,
}

/// Async fixture for Story 03 Feature 01.
pub struct SqlAccountBoundariesFixture {
    dsl: AccountBoundariesDsl,
}

impl AsyncFixture for SqlAccountBoundariesFixture {
    type ProtocolDriver = AccountBoundariesProtocolDriver;

    async fn setup() -> Self {
        let driver = AccountBoundariesProtocolDriver::setup(next_seed()).await;
        let dsl = AccountBoundariesDsl {
            driver,
            last_decision: None,
            last_outcome: None,
        };
        Self { dsl }
    }

    fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
        &mut self.dsl.driver
    }

    fn shutdown(self) -> impl Future<Output = ()> {
        core::future::ready(())
    }
}

/// Executable specification for Feature 01 of Story 03.
pub struct AccountBoundariesSpec<'a> {
    dsl: &'a mut AccountBoundariesDsl,
}

#[allow(clippy::unused_async)]
impl AccountBoundariesDsl {
    async fn given_alex_is_signed_in_to_acme_and_has_no_membership_in_beta(&self) {
        self.driver.sign_in_alex_to_acme().await;
    }

    async fn given_unlinked_sign_in_method_reports_alex_acme_email_address(&mut self) {
        self.driver
            .register_unlinked_method_with_alex_email()
            .await;
    }

    async fn given_alex_is_signed_in_to_acme_and_has_no_access_to_instance(&self) {
        self.driver.sign_in_alex_to_acme().await;
    }

    async fn when_alex_asks_to_enter_beta_app_with_acme_sign_in(&mut self) {
        self.last_decision = Some(self.driver.enter_beta_with_acme_sign_in().await);
    }

    async fn when_alex_tries_to_sign_in_to_acme_with_that_method(&mut self) {
        self.last_outcome = Some(self.driver.sign_in_acme_with_unlinked_method().await);
    }

    async fn when_alex_asks_to_enter_central_administration_app_with_acme_sign_in(&mut self) {
        self.last_decision = Some(self.driver.enter_central_admin_with_acme_sign_in().await);
    }

    async fn then_beta_app_denies_access(&self) {
        assert_eq!(self.last_decision, Some(AccessDecision::Denied));
    }

    async fn then_app_refuses_access_to_existing_acme_account(&self) {
        assert_eq!(self.last_outcome, Some(BoundaryOutcome::Refused));
        let unchanged = self.driver.verify_no_new_provider_link().await;
        assert!(unchanged);
    }

    async fn then_central_administration_app_denies_access(&self) {
        assert_eq!(self.last_decision, Some(AccessDecision::Denied));
    }
}

#[specification(tests = account_boundaries_cases, async_fixture)]
impl<'a> AccountBoundariesSpec<'a> {
    pub(crate) fn new(fixture: &'a mut SqlAccountBoundariesFixture) -> Self {
        Self {
            dsl: &mut fixture.dsl,
        }
    }

    /// Scenario 1: Alex cannot use the Acme sign-in to enter Beta.
    #[scenario]
    #[valtron::test]
    pub async fn alex_cannot_use_acme_sign_in_to_enter_beta(&mut self) {
        self.dsl
            .given_alex_is_signed_in_to_acme_and_has_no_membership_in_beta()
            .await;
        self.dsl
            .when_alex_asks_to_enter_beta_app_with_acme_sign_in()
            .await;
        self.dsl.then_beta_app_denies_access().await;
    }

    /// Scenario 2: Alex cannot enter Acme with an unlinked method.
    #[scenario]
    #[valtron::test]
    pub async fn alex_cannot_enter_acme_with_unlinked_method(&mut self) {
        self.dsl
            .given_unlinked_sign_in_method_reports_alex_acme_email_address()
            .await;
        self.dsl
            .when_alex_tries_to_sign_in_to_acme_with_that_method()
            .await;
        self.dsl
            .then_app_refuses_access_to_existing_acme_account()
            .await;
    }

    /// Scenario 3: Alex cannot use the Acme sign-in to enter the central administration app.
    #[scenario]
    #[valtron::test]
    pub async fn alex_cannot_use_acme_sign_in_to_enter_central_administration_app(&mut self) {
        self.dsl
            .given_alex_is_signed_in_to_acme_and_has_no_access_to_instance()
            .await;
        self.dsl
            .when_alex_asks_to_enter_central_administration_app_with_acme_sign_in()
            .await;
        self.dsl
            .then_central_administration_app_denies_access()
            .await;
    }
}

account_boundaries_cases!(sql_account_boundaries, SqlAccountBoundariesFixture);
