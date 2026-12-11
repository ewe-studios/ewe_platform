//! Add an exact email address to one verified, application-only allow policy.

use crate::deploy::{DeployError, GeneratedCloudflareApi};
use crate::generated::access::{
    access_policies_get_an_access_policy_request, access_policies_list_access_app_policies_request,
    access_policies_update_an_access_policy_request, AccessAppPolicyRequest,
    AccessAppPolicyResponse, AccessExactEmail, AccessExactEmailSelector,
    AccessPoliciesGetAnAccessPolicyArgs, AccessPoliciesListAccessAppPoliciesArgs,
    AccessPoliciesUpdateAnAccessPolicyArgs,
};

use super::personal_access::{identity_error, PersonalAccessApplication};

impl GeneratedCloudflareApi {
    /// Check the email format for a personal Worker.
    #[must_use]
    pub fn is_exact_personal_email(email: &str) -> bool {
        email.split_once('@').is_some_and(|(local, domain)| {
            !local.is_empty()
                && !domain.is_empty()
                && !domain.contains('@')
                && email
                    .bytes()
                    .all(|byte| byte.is_ascii_graphic() && byte != b'*')
        })
    }

    /// Resolve the initial policy for a managed Worker. Reject ambiguous or reusable policies.
    ///
    /// # Errors
    /// Returns an error when the provider cannot prove exclusive policy ownership.
    pub async fn personal_policy_id(
        &self,
        app: &PersonalAccessApplication,
    ) -> Result<String, DeployError> {
        self.verify_personal_access(app).await?;
        let mut page = 1_u32;
        let mut id = None;
        loop {
            let response = access_policies_list_access_app_policies_request(
                self.http.clone(),
                &AccessPoliciesListAccessAppPoliciesArgs {
                    account_id: self.account_id.clone(),
                    app_id: app.app_id.clone(),
                    page: Some(page.to_string()),
                    per_page: None,
                },
                &self.base_url,
                Some(self.auth()),
            )
            .await
            .map_err(|_| identity_error("Cloudflare denied the application policy list"))?;
            let rows = response
                .body
                .result
                .ok_or_else(|| identity_error("Cloudflare returned no policy list"))?;
            let total_pages = response
                .body
                .result_info
                .and_then(|info| info.get("total_pages")?.as_u64())
                .ok_or_else(|| {
                    identity_error("the managed policy list has no pagination information")
                })?;
            for row in rows {
                if row.name.as_deref() == Some("Initial access") {
                    let owned = owned_policy_id(&row)?;
                    if id.replace(owned.to_owned()).is_some() {
                        return Err(identity_error("multiple policies claim the managed name"));
                    }
                }
            }
            if u64::from(page) >= total_pages {
                break;
            }
            page = page
                .checked_add(1)
                .ok_or_else(|| identity_error("invalid policy page"))?;
        }
        id.ok_or_else(|| identity_error("the managed application policy is missing"))
    }

    async fn read_personal_policy(
        &self,
        app: &PersonalAccessApplication,
        id: &str,
    ) -> Result<AccessAppPolicyRequest, DeployError> {
        let response = access_policies_get_an_access_policy_request(
            self.http.clone(),
            &AccessPoliciesGetAnAccessPolicyArgs {
                account_id: self.account_id.clone(),
                app_id: app.app_id.clone(),
                policy_id: id.into(),
            },
            &self.base_url,
            Some(self.auth()),
        )
        .await
        .map_err(|_| identity_error("Cloudflare denied the application policy read"))?;
        let row = response
            .body
            .result
            .ok_or_else(|| identity_error("Cloudflare returned no application policy"))?;
        if owned_policy_id(&row)? != id {
            return Err(identity_error("the managed policy identity changed"));
        }
        Ok(AccessAppPolicyRequest {
            name: row.name.unwrap_or_default(),
            decision: row.decision.unwrap_or_default(),
            include: row
                .include
                .ok_or_else(|| identity_error("the managed policy has no include selectors"))?,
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

    /// Grant one email while the caller holds the deployment administration lock.
    ///
    /// # Errors
    /// Returns an error if the application identity, policy restrictions, or readback differs.
    pub async fn grant_personal_email(
        &self,
        app: &PersonalAccessApplication,
        id: &str,
        email: &str,
    ) -> Result<(), DeployError> {
        self.verify_personal_access(app).await?;
        if !Self::is_exact_personal_email(email) {
            return Err(identity_error("an exact email address is required"));
        }
        let mut body = self.read_personal_policy(app, id).await?;
        let selector = serde_json::to_value(AccessExactEmailSelector {
            email: AccessExactEmail {
                email: email.into(),
            },
        })
        .map_err(|_| identity_error("invalid email selector"))?;
        if body.include.iter().any(|existing| {
            serde_json::from_value::<AccessExactEmailSelector>(existing.clone())
                .is_ok_and(|entry| entry.email.email.eq_ignore_ascii_case(email))
        }) {
            return Ok(());
        }
        body.include.push(selector);
        let expected =
            serde_json::to_value(&body).map_err(|_| identity_error("invalid managed policy"))?;
        access_policies_update_an_access_policy_request(
            self.http.clone(),
            &AccessPoliciesUpdateAnAccessPolicyArgs {
                account_id: self.account_id.clone(),
                app_id: app.app_id.clone(),
                policy_id: id.into(),
                body,
            },
            &self.base_url,
            Some(self.auth()),
        )
        .await
        .map_err(|_| identity_error("Cloudflare denied the managed policy update"))?;
        let actual = self.read_personal_policy(app, id).await?;
        if serde_json::to_value(actual).map_err(|_| identity_error("invalid policy readback"))?
            != expected
        {
            return Err(identity_error(
                "the managed policy readback differs from the requested grant",
            ));
        }
        Ok(())
    }
}

fn owned_policy_id(row: &AccessAppPolicyResponse) -> Result<&str, DeployError> {
    if row.reusable != Some(false)
        || row.name.as_deref() != Some("Initial access")
        || row.decision.as_deref() != Some("allow")
    {
        return Err(identity_error(
            "the policy is not an application-only managed allow policy",
        ));
    }
    row.id
        .as_deref()
        .filter(|id| !id.is_empty())
        .ok_or_else(|| identity_error("the policy identifier is missing"))
}
