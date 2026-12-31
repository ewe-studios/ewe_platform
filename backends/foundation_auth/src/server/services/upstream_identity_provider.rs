//! Real [`IdentityProvider`] backed by configured upstream OAuth 2.0 and
//! `OpenID` Connect (OIDC) providers.
//!
//! Resolves active providers from `upstream_providers`, decrypts client secrets
//! through [`ProviderService`], exchanges authorization codes with PKCE, verifies
//! OIDC ID tokens against the provider JSON Web Key Set (JWKS), and reads the
//! normalized subject and email from the upstream userinfo endpoint.

use std::sync::Arc;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use foundation_context::Ctx;
use foundation_db::{DataValue, QueryStore, SqlRow};
use foundation_netio::{DynNetClient, HttpClientBuilder};
use futures_lite::StreamExt;
use tracing::warn;

use crate::accept_company_invitation::{GoogleIdentity, IdentityProvider};
use crate::server::models::provider::{ProviderMapping, ProviderType, UpstreamProvider};
use crate::server::services::ProviderService;
use crate::shared::discovery::DiscoveryClient;
use crate::shared::jwks::JwksManager;
use crate::shared::oauth_token::OAuthToken;
use crate::shared::upstream_client::{UpstreamOidcClient, UpstreamProfile};

/// Production [`IdentityProvider`] wired to configured upstream OAuth 2.0 and OIDC providers.
pub struct UpstreamIdentityProvider {
    query_store: Arc<dyn QueryStore>,
    provider_service: Option<Arc<ProviderService<dyn QueryStore>>>,
    issuer_url: String,
    http_client: DynNetClient,
    ctx: Ctx,
}

impl UpstreamIdentityProvider {
    /// Create a real upstream identity provider using the platform HTTP client.
    #[must_use]
    pub fn new(
        query_store: Arc<dyn QueryStore>,
        provider_service: Option<Arc<ProviderService<dyn QueryStore>>>,
        issuer_url: impl Into<String>,
        ctx: Ctx,
    ) -> Self {
        Self::with_http_client(
            query_store,
            provider_service,
            issuer_url,
            HttpClientBuilder::new().build(),
            ctx,
        )
    }

    /// Create an upstream identity provider using an explicit HTTP client.
    #[must_use]
    pub fn with_http_client(
        query_store: Arc<dyn QueryStore>,
        provider_service: Option<Arc<ProviderService<dyn QueryStore>>>,
        issuer_url: impl Into<String>,
        http_client: DynNetClient,
        ctx: Ctx,
    ) -> Self {
        Self {
            query_store,
            provider_service,
            issuer_url: issuer_url.into(),
            http_client,
            ctx,
        }
    }

    fn default_callback_url(&self, provider_id: &str) -> String {
        let origin = self.issuer_url.trim_end_matches('/');
        let id = urlencoding::encode(provider_id);
        format!("{origin}/auth/v1/social/{id}/callback")
    }

    async fn load_active_provider(&self, provider_id: &str) -> Option<UpstreamProvider> {
        let normalized = provider_id.trim().to_ascii_lowercase();
        if let Some(found) = lookup_provider_by_id(self.query_store.as_ref(), &normalized).await {
            if found.is_active && found.has_endpoints() {
                return Some(found);
            }
            return None;
        }
        // Alias fallback between `x` and legacy `twitter`.
        let alias = match normalized.as_str() {
            "x" => Some("twitter"),
            "twitter" => Some("x"),
            _ => None,
        }?;
        lookup_provider_by_id(self.query_store.as_ref(), alias)
            .await
            .filter(|p| p.is_active && p.has_endpoints())
    }

    async fn verify_oidc_id_token(
        &self,
        client: &UpstreamOidcClient,
        provider: &UpstreamProvider,
        token: &OAuthToken,
        expected_nonce: Option<&str>,
    ) -> Option<serde_json::Value> {
        let id_token = token.id_token.as_deref()?;
        let discovery = client.discovery()?;
        let mut manager = JwksManager::new(discovery.jwks_url(), None, self.ctx.clone());
        let keys = manager.get().await.ok()?;
        let key = match extract_id_token_kid(id_token).as_deref() {
            Some(kid) => keys.find_by_kid(kid)?,
            None => keys.keys.first()?,
        };
        let verifier = key
            .to_verifier(Some(&discovery.issuer), Some(&provider.client_id))
            .ok()?;
        let now = u64::try_from(crate::shared::clock::now_seconds(&self.ctx)).unwrap_or(0);
        let claims = verifier.verify_at(id_token, now).ok()?;
        if let Some(nonce) = expected_nonce {
            if !claims.verify_nonce(nonce) {
                return None;
            }
        }
        serde_json::to_value(&claims).ok()
    }
}

#[async_trait::async_trait]
impl IdentityProvider for UpstreamIdentityProvider {
    async fn verify(&self, code: &str) -> Option<GoogleIdentity> {
        self.verify_provider("google", code, None, None, None).await
    }

    async fn verify_provider(
        &self,
        provider_id: &str,
        code: &str,
        code_verifier: Option<&str>,
        redirect_uri: Option<&str>,
        nonce: Option<&str>,
    ) -> Option<GoogleIdentity> {
        if code.trim().is_empty() || provider_id.trim().is_empty() {
            return None;
        }

        let provider = self.load_active_provider(provider_id).await?;
        let entropy = self.ctx.require_env().ok()?.entropy();
        let callback_url = redirect_uri
            .filter(|uri| !uri.trim().is_empty())
            .map_or_else(
                || self.default_callback_url(&provider.id),
                ToOwned::to_owned,
            );

        let mut client = UpstreamOidcClient::with_client(
            self.http_client.clone(),
            provider.clone(),
            callback_url,
            entropy,
        );

        if provider.discovery_url.is_some() {
            let mut dc = DiscoveryClient::default();
            if let Err(err) = client.discover_and_configure(&mut dc).await {
                warn!(provider = %provider.id, error = %err, "upstream OIDC discovery failed");
                return None;
            }
        } else if let Err(err) = client.configure() {
            warn!(provider = %provider.id, error = %err, "upstream OAuth configuration failed");
            return None;
        }

        let client_secret = match self.provider_service.as_ref() {
            Some(service) => match service.decrypt_provider_secret(&provider) {
                Ok(secret) => secret,
                Err(err) => {
                    warn!(provider = %provider.id, error = %err, "failed to decrypt provider secret");
                    return None;
                }
            },
            None if provider.client_secret_ciphertext.is_some() => {
                warn!(
                    provider = %provider.id,
                    "provider has encrypted secret without ProviderService"
                );
                return None;
            }
            None => None,
        };

        let token = match client
            .exchange_code(
                code,
                code_verifier,
                client_secret.as_ref().map(|secret| secret.as_str()),
            )
            .await
        {
            Ok(tok) => tok,
            Err(err) => {
                warn!(provider = %provider.id, error = %err, "upstream code exchange failed");
                return None;
            }
        };

        let verified_id_claims = if provider.provider_type == ProviderType::Oidc {
            let Some(claims) = self
                .verify_oidc_id_token(&client, &provider, &token, nonce)
                .await
            else {
                warn!(provider = %provider.id, "OIDC ID token verification failed");
                return None;
            };
            Some(claims)
        } else {
            None
        };

        let profile = if client.userinfo_endpoint().is_some() {
            match client.fetch_userinfo(&token.access_token).await {
                Ok(profile) => profile,
                Err(err) => {
                    warn!(provider = %provider.id, error = %err, "upstream userinfo fetch failed");
                    return None;
                }
            }
        } else {
            let claims = verified_id_claims?;
            UpstreamProfile::from_id_token(&claims, &provider.mapping_config)?
        };

        if profile.sub.trim().is_empty() {
            return None;
        }

        Some(GoogleIdentity {
            subject: profile.sub,
            email: profile.email.unwrap_or_default(),
        })
    }
}

fn extract_id_token_kid(jwt: &str) -> Option<String> {
    let header_b64 = jwt.split('.').next()?;
    let bytes = URL_SAFE_NO_PAD.decode(header_b64).ok()?;
    let header: serde_json::Value = serde_json::from_slice(&bytes).ok()?;
    header.get("kid")?.as_str().map(String::from)
}

async fn lookup_provider_by_id(store: &dyn QueryStore, id: &str) -> Option<UpstreamProvider> {
    let mut stream = store
        .query(
            "SELECT id, name, provider_type, client_id, client_secret_ciphertext, \
             encryption_key_id, authorization_url, token_url, userinfo_url, discovery_url, \
             scopes, is_active, mapping_config, created_at, updated_at \
             FROM upstream_providers WHERE id = ?",
            &[DataValue::Text(id.to_string())],
        )
        .await
        .ok()?;
    match stream.next().await {
        Some(Ok(row)) => parse_row(&row),
        _ => None,
    }
}

fn parse_row(row: &SqlRow) -> Option<UpstreamProvider> {
    let pt: String = row.get_by_name("provider_type").ok()?;
    let scopes_json: String = row.get_by_name("scopes").ok()?;
    let mapping_json: String = row.get_by_name("mapping_config").ok()?;
    let is_active: i64 = row.get_by_name("is_active").ok()?;
    let scopes: Vec<String> = serde_json::from_str(&scopes_json).ok()?;
    let mapping_config: ProviderMapping = serde_json::from_str(&mapping_json).ok()?;

    Some(UpstreamProvider {
        id: row.get_by_name("id").ok()?,
        name: row.get_by_name("name").ok()?,
        provider_type: ProviderType::from_str_lenient(&pt),
        client_id: row.get_by_name("client_id").ok()?,
        client_secret_ciphertext: row.get_by_name("client_secret_ciphertext").ok()?,
        encryption_key_id: row.get_by_name("encryption_key_id").ok()?,
        authorization_url: row.get_by_name("authorization_url").ok()?,
        token_url: row.get_by_name("token_url").ok()?,
        userinfo_url: row.get_by_name("userinfo_url").ok()?,
        discovery_url: row.get_by_name("discovery_url").ok()?,
        scopes,
        is_active: is_active != 0,
        mapping_config,
        created_at: row.get_by_name("created_at").ok()?,
        updated_at: row.get_by_name("updated_at").ok()?,
    })
}
