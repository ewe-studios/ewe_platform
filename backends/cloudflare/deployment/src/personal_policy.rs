//! Update one exact-email rule and verify the resulting Access policy.

use foundation_auth::server_credential::Secret;
use foundation_cloudflare_access::access::{
    access_applications_get_an_access_application_request,
    access_policies_get_an_access_policy_request, access_policies_update_an_access_policy_request,
    AccessAppPolicyRequest, AccessAppPolicyResponse, AccessAppResponse,
    AccessApplicationsGetAnAccessApplicationArgs, AccessDestination, AccessExactEmail,
    AccessExactEmailSelector, AccessPoliciesGetAnAccessPolicyArgs,
    AccessPoliciesUpdateAnAccessPolicyArgs,
};
use foundation_netio::{DynNetClient, PreparedRequestBuilder};

/// Failure while updating one verified Access application policy.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PersonalPolicyError {
    /// The provider refused to read the selected policy.
    PolicyRead,
    /// The policy does not exist in this application.
    MissingPolicy,
    /// The returned policy differs from the selected policy.
    PolicyChanged,
    /// The policy omits its include selectors.
    MissingSelectors,
    /// The provider refused to read the Access application.
    ApplicationRead,
    /// The selected personal application is missing.
    MissingApplication,
    /// The application no longer protects exactly this Worker.
    ApplicationChanged,
    /// The given email does not identify one user.
    InvalidEmail,
    /// The generated email selector cannot be encoded.
    InvalidSelector,
    /// The policy cannot be encoded.
    InvalidPolicy,
    /// The provider refused to update the managed policy.
    PolicyWrite,
    /// The returned policy cannot be decoded.
    InvalidReadback,
    /// The returned policy differs from the requested change.
    Verification,
    /// The policy is shared, renamed, or no longer an allow policy.
    SharedPolicy,
    /// The provider omitted the policy identifier.
    MissingPolicyId,
}

impl PersonalPolicyError {
    /// Return a message that contains no credentials or policy selectors.
    #[must_use]
    pub const fn message(self) -> &'static str {
        match self {
            Self::PolicyRead => "Cloudflare denied the application policy read",
            Self::MissingPolicy => "Cloudflare returned no application policy",
            Self::PolicyChanged => "the managed policy identity changed",
            Self::MissingSelectors => "the managed policy has no include selectors",
            Self::ApplicationRead => "Cloudflare denied the Access application read",
            Self::MissingApplication => {
                "the Access application no longer protects a personal Worker"
            }
            Self::ApplicationChanged => "the Access application identity changed",
            Self::InvalidEmail => "an exact email address is required",
            Self::InvalidSelector => "invalid email selector",
            Self::InvalidPolicy => "invalid managed policy",
            Self::PolicyWrite => "Cloudflare denied the managed policy update",
            Self::InvalidReadback => "invalid policy readback",
            Self::Verification => "the managed policy readback differs from the requested grant",
            Self::SharedPolicy => "the policy is not an application-only managed allow policy",
            Self::MissingPolicyId => "the policy identifier is missing",
        }
    }
}

impl std::fmt::Display for PersonalPolicyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.message())
    }
}

impl std::error::Error for PersonalPolicyError {}

/// The API and the policy identifiers selected by a trusted application.
pub struct PersonalPolicyClient<'a> {
    /// HTTP client supplied by the host runtime.
    pub http: DynNetClient,
    /// Cloudflare account identifier.
    pub account: &'a str,
    /// Application identifier confirmed during deployment.
    pub application: &'a str,
    /// Immutable Worker identifier protected by the Access application.
    pub worker_tag: &'a str,
    /// Access application audience verified by the Worker.
    pub audience: &'a str,
    /// Managed policy identifier confirmed during deployment.
    pub policy: &'a str,
    /// Private provider credential for this administration operation.
    pub token: &'a Secret,
    /// Trusted Cloudflare API origin, or an injected test server.
    pub base_url: &'a str,
}

impl PersonalPolicyClient<'_> {
    fn auth(&self) -> impl FnOnce(&mut PreparedRequestBuilder) + '_ {
        |builder| {
            builder.set_bearer_token(self.token.expose());
        }
    }

    async fn read(&self) -> Result<AccessAppPolicyRequest, PersonalPolicyError> {
        let response = access_policies_get_an_access_policy_request(
            self.http.clone(),
            &AccessPoliciesGetAnAccessPolicyArgs {
                account_id: self.account.into(),
                app_id: self.application.into(),
                policy_id: self.policy.into(),
            },
            self.base_url,
            Some(self.auth()),
        )
        .await
        .map_err(|_| PersonalPolicyError::PolicyRead)?;
        let row = response
            .body
            .result
            .ok_or(PersonalPolicyError::MissingPolicy)?;
        if owned_policy_id(&row)? != self.policy {
            return Err(PersonalPolicyError::PolicyChanged);
        }
        Ok(AccessAppPolicyRequest {
            name: row.name.unwrap_or_default(),
            decision: row.decision.unwrap_or_default(),
            include: row.include.ok_or(PersonalPolicyError::MissingSelectors)?,
            approval_groups: row.approval_groups,
            approval_required: row.approval_required,
            connection_rules: row.connection_rules,
            exclude: row.exclude,
            isolation_required: row.isolation_required,
            mfa_config: row.mfa_config,
            precedence: row.precedence,
            purpose_justification_prompt: row.purpose_justification_prompt,
            purpose_justification_required: row.purpose_justification_required,
            require: row.require,
            session_duration: row.session_duration,
        })
    }

    async fn verify_application(&self) -> Result<(), PersonalPolicyError> {
        let application = access_applications_get_an_access_application_request(
            self.http.clone(),
            &AccessApplicationsGetAnAccessApplicationArgs {
                account_id: self.account.into(),
                app_id: self.application.into(),
            },
            self.base_url,
            Some(self.auth()),
        )
        .await
        .map_err(|_| PersonalPolicyError::ApplicationRead)?
        .body
        .result;
        let Some(AccessAppResponse::AccessPersonalWorkerResponse(app)) = application else {
            return Err(PersonalPolicyError::MissingApplication);
        };
        if app.r#type == "self_hosted"
            && app.id == self.application
            && app.aud == self.audience
            && matches!(app.destinations.as_slice(), [AccessDestination::AccessWorkerDestination(d)] if d.r#type == "worker" && d.worker_id == self.worker_tag)
            && app.oauth_configuration.and_then(|oauth| oauth.enabled) == Some(true)
        {
            Ok(())
        } else {
            Err(PersonalPolicyError::ApplicationChanged)
        }
    }

    /// Add an exact email and verify the policy readback before returning.
    ///
    /// # Errors
    /// Returns an error for an invalid email, a changed policy or a failed provider call.
    pub async fn ensure_email(&self, email: &str) -> Result<(), PersonalPolicyError> {
        self.ensure_emails(&[email.to_owned()]).await
    }

    /// Add every email and verify the complete policy readback before returning.
    ///
    /// The call keeps every existing selector and every other restriction. It
    /// writes once when at least one email is absent. The readback must equal
    /// the requested body. A concurrent writer that changes the policy first
    /// makes the readback differ, and the caller retries with a fresh set.
    ///
    /// # Errors
    /// Returns an error for an invalid email, a changed policy or a failed provider call.
    pub async fn ensure_emails(&self, emails: &[String]) -> Result<(), PersonalPolicyError> {
        if emails.is_empty() {
            return Ok(());
        }
        if emails.iter().any(|email| !is_exact_email(email)) {
            return Err(PersonalPolicyError::InvalidEmail);
        }
        self.verify_application().await?;
        let mut body = self.read().await?;
        let mut changed = false;
        for email in emails {
            if body.include.iter().any(|existing| {
                serde_json::from_value::<AccessExactEmailSelector>(existing.clone())
                    .is_ok_and(|entry| entry.email.email.eq_ignore_ascii_case(email))
            }) {
                continue;
            }
            let selector = serde_json::to_value(AccessExactEmailSelector {
                email: AccessExactEmail {
                    email: email.into(),
                },
            })
            .map_err(|_| PersonalPolicyError::InvalidSelector)?;
            body.include.push(selector);
            changed = true;
        }
        if !changed {
            return Ok(());
        }
        let expected =
            serde_json::to_value(&body).map_err(|_| PersonalPolicyError::InvalidPolicy)?;
        access_policies_update_an_access_policy_request(
            self.http.clone(),
            &AccessPoliciesUpdateAnAccessPolicyArgs {
                account_id: self.account.into(),
                app_id: self.application.into(),
                policy_id: self.policy.into(),
                body,
            },
            self.base_url,
            Some(self.auth()),
        )
        .await
        .map_err(|_| PersonalPolicyError::PolicyWrite)?;
        let actual = self.read().await?;
        if serde_json::to_value(actual).map_err(|_| PersonalPolicyError::InvalidReadback)?
            != expected
        {
            return Err(PersonalPolicyError::Verification);
        }
        Ok(())
    }
}

fn is_exact_email(email: &str) -> bool {
    email.split_once('@').is_some_and(|(local, domain)| {
        !local.is_empty()
            && !domain.is_empty()
            && !domain.contains('@')
            && email.bytes().all(|c| c.is_ascii_graphic() && c != b'*')
    })
}

pub(crate) fn owned_policy_id(row: &AccessAppPolicyResponse) -> Result<&str, PersonalPolicyError> {
    if row.reusable != Some(false)
        || row.name.as_deref() != Some("Initial access")
        || row.decision.as_deref() != Some("allow")
    {
        return Err(PersonalPolicyError::SharedPolicy);
    }
    row.id
        .as_deref()
        .filter(|id| !id.is_empty())
        .ok_or(PersonalPolicyError::MissingPolicyId)
}
