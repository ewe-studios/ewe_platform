//! Executable specifications for Story 03: Company application sign-in and
//! account boundaries.
//!
//! Covers:
//! - Feature 00 (`00-application-sign-in.md`): 9 scenarios
//! - Feature 01 (`01-company-account-boundaries.md`): 3 scenarios

use core::future::Future;
use core::ops::{Deref, DerefMut};
use std::sync::atomic::{AtomicU64, Ordering};

use ewe_specs::{scenario, specification, AsyncFixture};
use foundation_auth::accept_company_invitation::AccessDecision;
use foundation_auth::application_sign_in::{AppSignInMethod, Report, ReportOutcome, SignInOutcome};
use foundation_auth::company_account_boundaries::{App, BoundaryOutcome, BoundarySignInMethod};

use super::protocol_drivers::SqlAppSignInProtocolDriver;
use super::valtron;

static SEED_COUNTER: AtomicU64 = AtomicU64::new(300);

fn next_seed() -> u64 {
    SEED_COUNTER.fetch_add(1, Ordering::Relaxed)
}

/// Shared async fixture providing a migrated SQLite + Cedar + simulated clock driver for Story 03.
pub struct SqlAppSignInFixture {
    driver: SqlAppSignInProtocolDriver,
}

impl AsyncFixture for SqlAppSignInFixture {
    type ProtocolDriver = SqlAppSignInProtocolDriver;

    async fn setup() -> Self {
        let driver = SqlAppSignInProtocolDriver::setup(next_seed()).await;
        Self { driver }
    }

    fn protocol_driver(&mut self) -> &mut Self::ProtocolDriver {
        &mut self.driver
    }

    fn shutdown(self) -> impl Future<Output = ()> {
        core::future::ready(())
    }
}

// ============================================================================
// Feature 00: Sign in to a tenant app (9 scenarios)
// ============================================================================

/// Executable specification for Feature 00 of Story 03.
pub struct AppSignInSpec<'a> {
    driver: &'a mut SqlAppSignInProtocolDriver,
}

impl Deref for AppSignInSpec<'_> {
    type Target = SqlAppSignInProtocolDriver;

    fn deref(&self) -> &Self::Target {
        self.driver
    }
}

impl DerefMut for AppSignInSpec<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.driver
    }
}

#[specification(tests = app_sign_in_cases, async_fixture)]
impl<'a> AppSignInSpec<'a> {
    pub(crate) fn new(fixture: &'a mut SqlAppSignInFixture) -> Self {
        Self {
            driver: &mut fixture.driver,
        }
    }

    /// Scenario 1: Alex signs in to the Acme reporting app.
    #[scenario]
    #[valtron::test]
    pub async fn alex_signs_in_to_acme_reporting_app(&mut self) {
        let outcome = self
            .sign_in(
                &self.acme.clone(),
                &self.alex_user.clone(),
                AppSignInMethod::Linked {
                    password: self.alex_password.clone(),
                },
            )
            .await
            .expect("sign in");

        assert_eq!(
            outcome,
            SignInOutcome::SignedIn {
                account: self.alex_acme_account.clone(),
                requested_report: None,
            }
        );
    }

    /// Scenario 2: Alex stays signed out when account confirmation fails.
    #[scenario]
    #[valtron::test]
    pub async fn alex_stays_signed_out_when_account_confirmation_fails(&mut self) {
        let outcome = self
            .sign_in(
                &self.acme.clone(),
                &self.alex_user.clone(),
                AppSignInMethod::Unconfirmed,
            )
            .await
            .expect("sign in");

        assert_eq!(outcome, SignInOutcome::Refused);
    }

    /// Scenario 3: Alex returns after the Google email address changes.
    #[scenario]
    #[valtron::test]
    pub async fn alex_returns_after_google_email_address_changes(&mut self) {
        // Same stable Google subject, brand-new email address.
        self.identity_stub.register(
            "google-changed-email",
            &self.alex_google_sub,
            "alex.new.address@gmail.test",
        );

        let outcome = self
            .sign_in(
                &self.acme.clone(),
                &self.alex_user.clone(),
                AppSignInMethod::Google {
                    auth_code: "google-changed-email".to_string(),
                },
            )
            .await
            .expect("google sign in");

        assert_eq!(
            outcome,
            SignInOutcome::SignedIn {
                account: self.alex_acme_account.clone(),
                requested_report: None,
            }
        );
    }

    /// Scenario 4: Alex needs to sign in again after expiry.
    #[scenario]
    #[valtron::test]
    pub async fn alex_needs_to_sign_in_again_after_expiry(&mut self) {
        self.grant_report_access(&self.alex_acme_account.clone(), Report::Sales)
            .await;
        let _ = self
            .sign_in(
                &self.acme.clone(),
                &self.alex_user.clone(),
                AppSignInMethod::Linked {
                    password: self.alex_password.clone(),
                },
            )
            .await
            .expect("initial sign in");

        self.advance_past_session_expiry();

        let outcome = self
            .read_report(&self.acme.clone(), &self.alex_user.clone(), Report::Sales)
            .await
            .expect("read report after expiry");
        assert_eq!(outcome, ReportOutcome::SignInRequired);
    }

    /// Scenario 5: Alex returns to the Acme account after expiry with no pending report.
    #[scenario]
    #[valtron::test]
    pub async fn alex_returns_to_acme_account_after_expiry(&mut self) {
        let _ = self
            .sign_in(
                &self.acme.clone(),
                &self.alex_user.clone(),
                AppSignInMethod::Linked {
                    password: self.alex_password.clone(),
                },
            )
            .await
            .expect("initial sign in");
        self.advance_past_session_expiry();

        let outcome = self
            .sign_in(
                &self.acme.clone(),
                &self.alex_user.clone(),
                AppSignInMethod::Linked {
                    password: self.alex_password.clone(),
                },
            )
            .await
            .expect("re-sign in");

        assert_eq!(
            outcome,
            SignInOutcome::SignedIn {
                account: self.alex_acme_account.clone(),
                requested_report: None,
            }
        );
    }

    /// Scenario 6: Alex continues to the requested report after signing in again.
    #[scenario]
    #[valtron::test]
    pub async fn alex_continues_to_requested_report_after_signing_in_again(&mut self) {
        self.grant_report_access(&self.alex_acme_account.clone(), Report::Sales)
            .await;
        let _ = self
            .sign_in(
                &self.acme.clone(),
                &self.alex_user.clone(),
                AppSignInMethod::Linked {
                    password: self.alex_password.clone(),
                },
            )
            .await
            .expect("initial sign in");
        self.advance_past_session_expiry();

        let before = self
            .read_report(&self.acme.clone(), &self.alex_user.clone(), Report::Sales)
            .await
            .expect("request report after expiry");
        assert_eq!(before, ReportOutcome::SignInRequired);

        let re_sign_in = self
            .sign_in(
                &self.acme.clone(),
                &self.alex_user.clone(),
                AppSignInMethod::Linked {
                    password: self.alex_password.clone(),
                },
            )
            .await
            .expect("re-sign in");
        assert_eq!(
            re_sign_in,
            SignInOutcome::SignedIn {
                account: self.alex_acme_account.clone(),
                requested_report: Some(Report::Sales),
            }
        );

        let report = self
            .read_report(&self.acme.clone(), &self.alex_user.clone(), Report::Sales)
            .await
            .expect("read sales report");
        assert_eq!(report, ReportOutcome::Report(Report::Sales));
    }

    /// Scenario 7: Alex reads a report with permission.
    #[scenario]
    #[valtron::test]
    pub async fn alex_reads_report_with_permission(&mut self) {
        self.grant_report_access(&self.alex_acme_account.clone(), Report::Sales)
            .await;
        let _ = self
            .sign_in(
                &self.acme.clone(),
                &self.alex_user.clone(),
                AppSignInMethod::Linked {
                    password: self.alex_password.clone(),
                },
            )
            .await
            .expect("sign in");

        let outcome = self
            .read_report(&self.acme.clone(), &self.alex_user.clone(), Report::Sales)
            .await
            .expect("read sales");
        assert_eq!(outcome, ReportOutcome::Report(Report::Sales));
    }

    /// Scenario 8: Alex cannot read a report without permission.
    #[scenario]
    #[valtron::test]
    pub async fn alex_cannot_read_report_without_permission(&mut self) {
        let _ = self
            .sign_in(
                &self.acme.clone(),
                &self.alex_user.clone(),
                AppSignInMethod::Linked {
                    password: self.alex_password.clone(),
                },
            )
            .await
            .expect("sign in");

        let outcome = self
            .read_report(&self.acme.clone(), &self.alex_user.clone(), Report::Payroll)
            .await
            .expect("read payroll");
        assert_eq!(outcome, ReportOutcome::Denied);
    }

    /// Scenario 9: Alex's report permissions do not change after sign-in and a report read.
    #[scenario]
    #[valtron::test]
    pub async fn alex_report_permissions_do_not_change_after_sign_in_and_read(&mut self) {
        self.grant_report_access(&self.alex_acme_account.clone(), Report::Sales)
            .await;
        let _ = self
            .sign_in(
                &self.acme.clone(),
                &self.alex_user.clone(),
                AppSignInMethod::Linked {
                    password: self.alex_password.clone(),
                },
            )
            .await
            .expect("sign in");

        let outcome = self
            .read_report(&self.acme.clone(), &self.alex_user.clone(), Report::Sales)
            .await
            .expect("read sales");
        assert_eq!(outcome, ReportOutcome::Report(Report::Sales));
        assert!(
            self.can_read_report(&self.alex_acme_account.clone(), Report::Sales)
                .await
        );
        assert!(
            !self
                .can_read_report(&self.alex_acme_account.clone(), Report::Payroll)
                .await
        );
    }
}

app_sign_in_cases!(sql_app_sign_in, SqlAppSignInFixture);

// ============================================================================
// Feature 01: Keep tenant accounts separate (3 scenarios)
// ============================================================================

/// Executable specification for Feature 01 of Story 03.
pub struct AccountBoundariesSpec<'a> {
    driver: &'a mut SqlAppSignInProtocolDriver,
}

impl Deref for AccountBoundariesSpec<'_> {
    type Target = SqlAppSignInProtocolDriver;

    fn deref(&self) -> &Self::Target {
        self.driver
    }
}

impl DerefMut for AccountBoundariesSpec<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.driver
    }
}

#[specification(tests = account_boundaries_cases, async_fixture)]
impl<'a> AccountBoundariesSpec<'a> {
    pub(crate) fn new(fixture: &'a mut SqlAppSignInFixture) -> Self {
        Self {
            driver: &mut fixture.driver,
        }
    }

    /// Scenario 1: Alex cannot use the Acme sign-in to enter Beta.
    #[scenario]
    #[valtron::test]
    pub async fn alex_cannot_use_acme_sign_in_to_enter_beta(&mut self) {
        let sign_in = self
            .boundary_sign_in(
                &self.acme.clone(),
                &self.alex_user.clone(),
                BoundarySignInMethod::LinkedPassword {
                    password: self.alex_password.clone(),
                },
            )
            .await
            .expect("sign in acme");
        assert_eq!(
            sign_in,
            BoundaryOutcome::SignedIn(self.alex_acme_account.clone())
        );

        let decision = self
            .enter_app(
                &self.acme.clone(),
                &self.alex_acme_account.id.clone(),
                App::Tenant(self.beta.clone()),
            )
            .await
            .expect("enter beta");
        assert_eq!(decision, AccessDecision::Denied);
    }

    /// Scenario 2: Alex cannot enter Acme with an unlinked method reporting the same email.
    #[scenario]
    #[valtron::test]
    pub async fn alex_cannot_enter_acme_with_unlinked_method(&mut self) {
        let before_links = self.count_provider_links(&self.alex_user.clone()).await;

        // Different unlinked subject reporting Alex's exact Acme email address.
        self.identity_stub.register(
            "unlinked-same-email-code",
            "unlinked-foreign-subject",
            &self.alex_email,
        );

        let outcome = self
            .boundary_sign_in(
                &self.acme.clone(),
                &self.alex_user.clone(),
                BoundarySignInMethod::UnlinkedGoogle {
                    auth_code: "unlinked-same-email-code".to_string(),
                },
            )
            .await
            .expect("boundary sign in");
        assert_eq!(outcome, BoundaryOutcome::Refused);

        let after_links = self.count_provider_links(&self.alex_user.clone()).await;
        assert_eq!(
            before_links, after_links,
            "matching email must never auto-link a new sign-in method"
        );
    }

    /// Scenario 3: Alex cannot use the Acme sign-in to enter the central administration app.
    #[scenario]
    #[valtron::test]
    pub async fn alex_cannot_use_acme_sign_in_to_enter_central_administration_app(&mut self) {
        let sign_in = self
            .boundary_sign_in(
                &self.acme.clone(),
                &self.alex_user.clone(),
                BoundarySignInMethod::LinkedPassword {
                    password: self.alex_password.clone(),
                },
            )
            .await
            .expect("sign in acme");
        assert_eq!(
            sign_in,
            BoundaryOutcome::SignedIn(self.alex_acme_account.clone())
        );

        let decision = self
            .enter_app(
                &self.acme.clone(),
                &self.alex_acme_account.id.clone(),
                App::CentralAdministration,
            )
            .await
            .expect("enter central admin");
        assert_eq!(decision, AccessDecision::Denied);
    }
}

account_boundaries_cases!(sql_account_boundaries, SqlAppSignInFixture);
