//! Add an exact email address to one verified, application-only allow policy.

use crate::deploy::{DeployError, GeneratedCloudflareApi};
use crate::generated::access::{
    access_policies_list_access_app_policies_request, AccessPoliciesListAccessAppPoliciesArgs,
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
                    let owned = crate::personal_policy::owned_policy_id(&row)
                        .map_err(|e| identity_error(e.message()))?;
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
        if !Self::is_exact_personal_email(email) {
            return Err(identity_error("an exact email address is required"));
        }
        crate::personal_policy::PersonalPolicyClient {
            http: self.http.clone(),
            account: &self.account_id,
            application: &app.app_id,
            audience: &app.audience,
            worker_tag: &app.worker_tag,
            policy: id,
            token: &self.token,
            base_url: &self.base_url,
        }
        .ensure_email(email)
        .await
        .map_err(|e| identity_error(e.message()))
    }
}
