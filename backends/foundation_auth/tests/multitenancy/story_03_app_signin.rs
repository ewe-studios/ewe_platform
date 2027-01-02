//! Executable specification for Story 03, Feature 00: Sign in to a tenant app.
//!
//! Covers all 9 scenarios from `00-application-sign-in.md` against the real
//! SQLite + Cedar + simulated-clock [`SqlAppSignInService`].

use core::future::Future;
use std::sync::atomic::{AtomicU64, Ordering};

use ewe_specs::{scenario, specification, AsyncFixture};
use foundation_auth::application_sign_in::{
    Account, AppSignInMethod, Report, ReportOutcome, SignInOutcome,
};

use super::protocol_drivers::SqlAppSignInProtocolDriver;
use super::valtron;

static SEED_COUNTER: AtomicU64 = AtomicU64::new(300);

fn next_seed() -> u64 {
    SEED_COUNTER.fetch_add(1, Ordering::Relaxed)
}

/// Concrete protocol driver for Story 03 Feature 00.
pub struct AppSignInProtocolDriver {
    inner: SqlAppSignInProtocolDriver,
}

impl AppSignInProtocolDriver {
    pub async fn setup(seed: u64) -> Self {
        Self {
            inner: SqlAppSignInProtocolDriver::setup(seed).await,
        }
    }

    pub fn alex_acme_account(&self) -> Account {
        self.inner.alex_acme_account.clone()
    }

    pub fn confirm_linked_method_exists(&self) -> bool {
        !self.inner.alex_password.is_empty()
    }

    pub fn register_google_changed_email(&self) {
        self.inner.identity_stub.register(
            "google-changed-email",
            &self.inner.alex_google_sub,
            "alex.new.address@gmail.test",
        );
    }

    pub async fn grant_sales_report_permission(&self) {
        self.inner
            .grant_report_access(&self.inner.alex_acme_account.clone(), Report::Sales)
            .await;
    }

    pub async fn verify_no_payroll_permission(&self) -> bool {
        !self
            .inner
            .can_read_report(&self.inner.alex_acme_account.clone(), Report::Payroll)
            .await
    }

    pub async fn verify_sales_permission(&self) -> bool {
        self.inner
            .can_read_report(&self.inner.alex_acme_account.clone(), Report::Sales)
            .await
    }

    pub async fn sign_in_with_linked_method(&self) -> SignInOutcome {
        self.inner
            .sign_in(
                &self.inner.acme.clone(),
                &self.inner.alex_user.clone(),
                AppSignInMethod::Linked {
                    password: self.inner.alex_password.clone(),
                },
            )
            .await
            .expect("sign in with linked method")
    }

    pub async fn sign_in_with_unconfirmed_method(&self) -> SignInOutcome {
        self.inner
            .sign_in(
                &self.inner.acme.clone(),
                &self.inner.alex_user.clone(),
                AppSignInMethod::Unconfirmed,
            )
            .await
            .expect("sign in with unconfirmed method")
    }

    pub async fn sign_in_with_google_changed_email(&self) -> SignInOutcome {
        self.inner
            .sign_in(
                &self.inner.acme.clone(),
                &self.inner.alex_user.clone(),
                AppSignInMethod::Google {
                    auth_code: "google-changed-email".to_string(),
                },
            )
            .await
            .expect("sign in with google")
    }

    pub async fn establish_expired_sign_in(&self) {
        let _ = self.sign_in_with_linked_method().await;
        self.inner.advance_past_session_expiry();
    }

    pub async fn establish_pending_sales_report_after_expiry(&self) {
        let _ = self.sign_in_with_linked_method().await;
        self.inner.advance_past_session_expiry();
        let before = self.request_sales_report().await;
        assert_eq!(before, ReportOutcome::SignInRequired);
    }

    pub async fn request_sales_report(&self) -> ReportOutcome {
        self.inner
            .read_report(
                &self.inner.acme.clone(),
                &self.inner.alex_user.clone(),
                Report::Sales,
            )
            .await
            .expect("read sales report")
    }

    pub async fn request_payroll_report(&self) -> ReportOutcome {
        self.inner
            .read_report(
                &self.inner.acme.clone(),
                &self.inner.alex_user.clone(),
                Report::Payroll,
            )
            .await
            .expect("read payroll report")
    }

    pub fn signed_in_matches_alex(&self, outcome: Option<&SignInOutcome>) -> bool {
        let expected = &self.inner.alex_acme_account;
        matches!(
            outcome,
            Some(SignInOutcome::SignedIn { account, .. }) if account == expected
        )
    }

    pub fn signed_in_has_no_report(&self, outcome: Option<&SignInOutcome>) -> bool {
        let _ = &self.inner;
        matches!(
            outcome,
            Some(SignInOutcome::SignedIn {
                requested_report: None,
                ..
            })
        )
    }

    pub fn signed_in_opens_sales_report(&self, outcome: Option<&SignInOutcome>) -> bool {
        let _ = &self.inner;
        matches!(
            outcome,
            Some(SignInOutcome::SignedIn {
                requested_report: Some(Report::Sales),
                ..
            })
        )
    }
}

/// DSL state for Story 03 Feature 00 scenarios.
pub struct AppSignInDsl {
    driver: AppSignInProtocolDriver,
    last_sign_in: Option<SignInOutcome>,
    last_report: Option<ReportOutcome>,
}

/// Async fixture for Story 03 Feature 00.
pub struct SqlAppSignInFixture {
    dsl: AppSignInDsl,
}

impl AsyncFixture for SqlAppSignInFixture {
    type ProtocolDriver = AppSignInProtocolDriver;

    async fn setup() -> Self {
        let driver = AppSignInProtocolDriver::setup(next_seed()).await;
        let dsl = AppSignInDsl {
            driver,
            last_sign_in: None,
            last_report: None,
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

/// Executable specification for Feature 00 of Story 03.
pub struct AppSignInSpec<'a> {
    dsl: &'a mut AppSignInDsl,
}

#[allow(clippy::unused_async)]
impl AppSignInDsl {
    async fn given_alex_is_signed_out_and_has_linked_sign_in_method(&self) {
        assert!(self.driver.confirm_linked_method_exists());
    }

    async fn given_alex_is_signed_out_and_sign_in_proof_cannot_confirm_acme_account(&self) {
        assert!(self.driver.confirm_linked_method_exists());
    }

    async fn given_alex_linked_google_account_now_has_different_email_address(&self) {
        self.driver.register_google_changed_email();
    }

    async fn given_alex_acme_sign_in_has_expired(&self) {
        self.driver.establish_expired_sign_in().await;
    }

    async fn and_acme_permits_alex_to_read_sales_report(&self) {
        self.driver.grant_sales_report_permission().await;
    }

    async fn and_alex_has_no_pending_report_request(&self) {
        assert!(self.driver.confirm_linked_method_exists());
    }

    async fn and_alex_has_linked_sign_in_method(&self) {
        assert!(self.driver.confirm_linked_method_exists());
    }

    async fn given_sales_report_is_alex_pending_request_after_expiry(&self) {
        self.driver.grant_sales_report_permission().await;
        self.driver
            .establish_pending_sales_report_after_expiry()
            .await;
    }

    async fn given_alex_is_signed_in_to_acme_account(&mut self) {
        self.last_sign_in = Some(self.driver.sign_in_with_linked_method().await);
    }

    async fn and_acme_grants_alex_no_permission_to_read_payroll_report(&self) {
        assert!(self.driver.verify_no_payroll_permission().await);
    }

    async fn when_alex_signs_in_with_linked_method(&mut self) {
        self.last_sign_in = Some(self.driver.sign_in_with_linked_method().await);
    }

    async fn when_alex_tries_to_sign_in(&mut self) {
        self.last_sign_in = Some(self.driver.sign_in_with_unconfirmed_method().await);
    }

    async fn when_alex_signs_in_with_google_account(&mut self) {
        self.last_sign_in = Some(self.driver.sign_in_with_google_changed_email().await);
    }

    async fn when_alex_asks_to_read_sales_report(&mut self) {
        self.last_report = Some(self.driver.request_sales_report().await);
    }

    async fn when_alex_signs_in_again_with_linked_method(&mut self) {
        self.last_sign_in = Some(self.driver.sign_in_with_linked_method().await);
    }

    async fn when_alex_asks_to_read_payroll_report(&mut self) {
        self.last_report = Some(self.driver.request_payroll_report().await);
    }

    async fn when_alex_reads_sales_report(&mut self) {
        self.last_report = Some(self.driver.request_sales_report().await);
    }

    async fn then_app_recognises_alex_acme_account_as_signed_in(&self) {
        assert_eq!(
            self.last_sign_in,
            Some(SignInOutcome::SignedIn {
                account: self.driver.alex_acme_account(),
                requested_report: None,
            })
        );
    }

    async fn then_app_refuses_sign_in(&self) {
        assert_eq!(self.last_sign_in, Some(SignInOutcome::Refused));
    }

    async fn then_app_recognises_alex_existing_acme_account_as_signed_in(&self) {
        assert!(self
            .driver
            .signed_in_matches_alex(self.last_sign_in.as_ref()));
    }

    async fn then_app_asks_alex_to_sign_in_again(&self) {
        assert_eq!(self.last_report, Some(ReportOutcome::SignInRequired));
    }

    async fn and_app_opens_no_report(&self) {
        assert!(self
            .driver
            .signed_in_has_no_report(self.last_sign_in.as_ref()));
    }

    async fn and_app_opens_requested_sales_report(&self) {
        assert!(self
            .driver
            .signed_in_opens_sales_report(self.last_sign_in.as_ref()));
        let report = self.driver.request_sales_report().await;
        assert_eq!(report, ReportOutcome::Report(Report::Sales));
    }

    async fn then_app_shows_sales_report(&self) {
        assert_eq!(self.last_report, Some(ReportOutcome::Report(Report::Sales)));
    }

    async fn then_app_denies_payroll_report_request(&self) {
        assert_eq!(self.last_report, Some(ReportOutcome::Denied));
    }

    async fn and_acme_still_permits_alex_to_read_sales_report(&self) {
        assert!(self.driver.verify_sales_permission().await);
    }

    async fn and_acme_still_grants_alex_no_permission_to_read_payroll_report(&self) {
        assert!(self.driver.verify_no_payroll_permission().await);
    }
}

#[specification(tests = app_sign_in_cases, async_fixture)]
impl<'a> AppSignInSpec<'a> {
    pub(crate) fn new(fixture: &'a mut SqlAppSignInFixture) -> Self {
        Self {
            dsl: &mut fixture.dsl,
        }
    }

    /// Scenario 1: Alex signs in to the Acme reporting app.
    #[scenario]
    #[valtron::test]
    pub async fn alex_signs_in_to_acme_reporting_app(&mut self) {
        self.dsl
            .given_alex_is_signed_out_and_has_linked_sign_in_method()
            .await;
        self.dsl.when_alex_signs_in_with_linked_method().await;
        self.dsl
            .then_app_recognises_alex_acme_account_as_signed_in()
            .await;
    }

    /// Scenario 2: Alex stays signed out when account confirmation fails.
    #[scenario]
    #[valtron::test]
    pub async fn alex_stays_signed_out_when_account_confirmation_fails(&mut self) {
        self.dsl
            .given_alex_is_signed_out_and_sign_in_proof_cannot_confirm_acme_account()
            .await;
        self.dsl.when_alex_tries_to_sign_in().await;
        self.dsl.then_app_refuses_sign_in().await;
    }

    /// Scenario 3: Alex returns after the Google email address changes.
    #[scenario]
    #[valtron::test]
    pub async fn alex_returns_after_google_email_address_changes(&mut self) {
        self.dsl
            .given_alex_linked_google_account_now_has_different_email_address()
            .await;
        self.dsl.when_alex_signs_in_with_google_account().await;
        self.dsl
            .then_app_recognises_alex_existing_acme_account_as_signed_in()
            .await;
    }

    /// Scenario 4: Alex needs to sign in again after expiry.
    #[scenario]
    #[valtron::test]
    pub async fn alex_needs_to_sign_in_again_after_expiry(&mut self) {
        self.dsl.given_alex_acme_sign_in_has_expired().await;
        self.dsl.and_acme_permits_alex_to_read_sales_report().await;
        self.dsl.when_alex_asks_to_read_sales_report().await;
        self.dsl.then_app_asks_alex_to_sign_in_again().await;
    }

    /// Scenario 5: Alex returns to the Acme account after expiry.
    #[scenario]
    #[valtron::test]
    pub async fn alex_returns_to_acme_account_after_expiry(&mut self) {
        self.dsl.given_alex_acme_sign_in_has_expired().await;
        self.dsl.and_alex_has_no_pending_report_request().await;
        self.dsl.and_alex_has_linked_sign_in_method().await;
        self.dsl.when_alex_signs_in_again_with_linked_method().await;
        self.dsl
            .then_app_recognises_alex_existing_acme_account_as_signed_in()
            .await;
        self.dsl.and_app_opens_no_report().await;
    }

    /// Scenario 6: Alex continues to the requested report after signing in again.
    #[scenario]
    #[valtron::test]
    pub async fn alex_continues_to_requested_report_after_signing_in_again(&mut self) {
        self.dsl
            .given_sales_report_is_alex_pending_request_after_expiry()
            .await;
        self.dsl.and_acme_permits_alex_to_read_sales_report().await;
        self.dsl.and_alex_has_linked_sign_in_method().await;
        self.dsl.when_alex_signs_in_again_with_linked_method().await;
        self.dsl
            .then_app_recognises_alex_existing_acme_account_as_signed_in()
            .await;
        self.dsl.and_app_opens_requested_sales_report().await;
    }

    /// Scenario 7: Alex reads a report with permission.
    #[scenario]
    #[valtron::test]
    pub async fn alex_reads_report_with_permission(&mut self) {
        self.dsl.given_alex_is_signed_in_to_acme_account().await;
        self.dsl.and_acme_permits_alex_to_read_sales_report().await;
        self.dsl.when_alex_asks_to_read_sales_report().await;
        self.dsl.then_app_shows_sales_report().await;
    }

    /// Scenario 8: Alex cannot read a report without permission.
    #[scenario]
    #[valtron::test]
    pub async fn alex_cannot_read_report_without_permission(&mut self) {
        self.dsl.given_alex_is_signed_in_to_acme_account().await;
        self.dsl
            .and_acme_grants_alex_no_permission_to_read_payroll_report()
            .await;
        self.dsl.when_alex_asks_to_read_payroll_report().await;
        self.dsl.then_app_denies_payroll_report_request().await;
    }

    /// Scenario 9: Alex's report permissions do not change after sign-in and a report read.
    #[scenario]
    #[valtron::test]
    pub async fn alex_report_permissions_do_not_change_after_sign_in_and_read(&mut self) {
        self.dsl.given_alex_is_signed_in_to_acme_account().await;
        self.dsl.and_acme_permits_alex_to_read_sales_report().await;
        self.dsl
            .and_acme_grants_alex_no_permission_to_read_payroll_report()
            .await;
        self.dsl.when_alex_reads_sales_report().await;
        self.dsl.then_app_shows_sales_report().await;
        self.dsl
            .and_acme_still_permits_alex_to_read_sales_report()
            .await;
        self.dsl
            .and_acme_still_grants_alex_no_permission_to_read_payroll_report()
            .await;
    }
}

app_sign_in_cases!(sql_app_sign_in, SqlAppSignInFixture);
