//! Cloudflare Access Managed OAuth metadata and public-client flow.

use serde::Deserialize;
use url::Url;

/// The configured Cloudflare Access resource and its authorization server.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AccessResource {
    resource: Url,
    resource_id: String,
    issuer: Url,
}

/// The number of response body bytes kept in an exchange diagnostic by default.
///
/// 256 bytes show the fields of a typical OAuth error or token document.
const DEFAULT_DIAGNOSTIC_LIMIT: usize = 256;

/// A Managed OAuth response failed verification or could not be used.
#[derive(Clone, Debug, Eq, PartialEq, derive_more::Display)]
pub enum AccessOAuthError {
    /// The discovered resource, issuer, or endpoints do not match.
    #[display("the Cloudflare Access OAuth metadata does not match the registered resource")]
    Metadata,
    /// The Access application did not offer a Managed OAuth challenge.
    #[display("the Cloudflare endpoint did not offer a Managed OAuth challenge")]
    MissingChallenge,
    /// The server refused or could not complete the exchange.
    #[display("the Cloudflare Access OAuth request failed")]
    Exchange,
    /// The provider returned an unexpected response to an OAuth request.
    #[display("the Cloudflare Access OAuth request failed: HTTP {status}: {detail}")]
    ExchangeResponse {
        /// The HTTP status code of the response.
        status: usize,
        /// A bounded, redacted excerpt of the response body.
        detail: String,
    },
    /// The OAuth request did not reach the provider.
    #[display("the Cloudflare Access OAuth request failed: {reason}")]
    ExchangeTransport {
        /// A bounded description of the transport error.
        reason: String,
    },
    /// The saved grant expires or the provider denies renewal.
    #[display("sign in to the Cloudflare host again")]
    Reauthenticate,
    /// The provider refused an OAuth request and the user must sign in again.
    #[display("sign in to the Cloudflare host again: HTTP {status}: {detail}")]
    ReauthenticateResponse {
        /// The HTTP status code of the response.
        status: usize,
        /// A bounded, redacted excerpt of the response body.
        detail: String,
    },
    /// A required effect source is unavailable.
    #[display("the OAuth flow lacks its configured effect source")]
    Environment,
    /// The temporary callback failed or reached its time limit.
    #[display("the Cloudflare Access OAuth callback did not complete")]
    Callback,
    /// The default browser could not be started.
    #[display("cannot start the system browser for Cloudflare Access OAuth")]
    Browser,
}

impl std::error::Error for AccessOAuthError {}

impl AccessResource {
    /// Validate a protected-resource document for an HTTPS control plane.
    ///
    /// # Errors
    /// Rejects a different resource or an unrecognized Access authorization server.
    pub fn verify(endpoint: &str, document: &[u8]) -> Result<Self, AccessOAuthError> {
        let endpoint = secure_url(endpoint)?;
        let document: ResourceMetadata =
            serde_json::from_slice(document).map_err(|_| AccessOAuthError::Metadata)?;
        let resource = secure_url(&document.resource)?;
        if endpoint.origin() != resource.origin() || endpoint.path() != resource.path() {
            return Err(AccessOAuthError::Metadata);
        }

        let [authority] = document.authorization_servers.as_slice() else {
            return Err(AccessOAuthError::Metadata);
        };
        let issuer = trusted_issuer(authority)?;
        Ok(Self {
            resource,
            resource_id: document.resource,
            issuer,
        })
    }

    /// Returns the exact resource identifier from the metadata.
    #[must_use]
    pub fn resource_id(&self) -> &str {
        &self.resource_id
    }

    /// Returns the HTTPS authorization-server metadata URL.
    #[must_use]
    pub fn authorization_metadata_url(&self) -> Url {
        let mut url = self.issuer.clone();
        url.set_path("/.well-known/oauth-authorization-server");
        url
    }
}

#[derive(Deserialize)]
struct ResourceMetadata {
    resource: String,
    authorization_servers: Vec<String>,
}

fn trusted_issuer(authority: &str) -> Result<Url, AccessOAuthError> {
    let issuer = secure_url(authority)?;
    let host = issuer.host_str().ok_or(AccessOAuthError::Metadata)?;
    let team = host.strip_suffix(".cloudflareaccess.com");
    if issuer.port().is_some()
        || issuer.path() != "/"
        || !team.is_some_and(|value| !value.is_empty() && !value.contains('.'))
    {
        return Err(AccessOAuthError::Metadata);
    }
    Ok(issuer)
}

fn validate_redirect(redirect: &Url) -> Result<(), AccessOAuthError> {
    let local = redirect.scheme() == "http"
        && redirect.host_str() == Some("127.0.0.1")
        && redirect.port().is_some();
    if ((!local && redirect.scheme() != "https") || redirect.host_str().is_none())
        || redirect.query().is_some()
        || redirect.fragment().is_some()
        || !redirect.username().is_empty()
        || redirect.password().is_some()
    {
        return Err(AccessOAuthError::Callback);
    }
    Ok(())
}

fn secure_url(value: &str) -> Result<Url, AccessOAuthError> {
    let url = Url::parse(value).map_err(|_| AccessOAuthError::Metadata)?;
    if url.scheme() != "https"
        || url.host().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err(AccessOAuthError::Metadata);
    }
    Ok(url)
}

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use foundation_context::Ctx;
use foundation_netio::shared::client::http_client::HttpClient;
use foundation_netio::{
    shared::http::{SendSafeBody, SimpleHeader, SimpleMethod, SimpleResponse, Status},
    PreparedRequestBuilder,
};
use futures::StreamExt as _;
use serde::{de::DeserializeOwned, Serialize};
use sha2::{Digest, Sha256};
use std::sync::Arc;

use crate::shared::Secret;

#[derive(Deserialize)]
struct AuthorityMetadata {
    issuer: String,
    authorization_endpoint: String,
    token_endpoint: String,
    registration_endpoint: String,
    response_types_supported: Vec<String>,
    grant_types_supported: Vec<String>,
    token_endpoint_auth_methods_supported: Vec<String>,
    code_challenge_methods_supported: Vec<String>,
}

struct Authority {
    authorize: Url,
    token: Url,
    register: Url,
}

impl AuthorityMetadata {
    fn verify(self, resource: &AccessResource) -> Result<Authority, AccessOAuthError> {
        let issuer = if Some(self.issuer.as_str()) == resource.issuer.host_str() {
            resource.issuer.clone()
        } else {
            secure_url(&self.issuer)?
        };
        let supports = |list: &[String], value: &str| list.iter().any(|item| item == value);
        if issuer != resource.issuer
            || !supports(&self.response_types_supported, "code")
            || !supports(&self.grant_types_supported, "authorization_code")
            || !supports(&self.grant_types_supported, "refresh_token")
            || !supports(&self.token_endpoint_auth_methods_supported, "none")
            || !supports(&self.code_challenge_methods_supported, "S256")
        {
            return Err(AccessOAuthError::Metadata);
        }
        let verified = |value| same_origin(&issuer, value);
        Ok(Authority {
            authorize: verified(&self.authorization_endpoint)?,
            token: verified(&self.token_endpoint)?,
            register: verified(&self.registration_endpoint)?,
        })
    }
}

fn same_origin(expected: &Url, candidate: &str) -> Result<Url, AccessOAuthError> {
    let candidate = secure_url(candidate)?;
    if expected.origin() != candidate.origin() {
        return Err(AccessOAuthError::Metadata);
    }
    Ok(candidate)
}

fn challenge_metadata(header: &str) -> Option<&str> {
    let (scheme, parameters) = header.split_once(char::is_whitespace)?;
    if !scheme.eq_ignore_ascii_case("bearer") {
        return None;
    }
    let mut quoted = false;
    let mut escaped = false;
    let mut resource = None;
    for param in parameters.split(|character| {
        if escaped {
            escaped = false;
            return false;
        }
        match character {
            '\\' if quoted => escaped = true,
            '"' => quoted = !quoted,
            ',' if !quoted => return true,
            _ => {}
        }
        false
    }) {
        let (key, value) = param.trim().split_once('=')?;
        if key.trim().eq_ignore_ascii_case("resource_metadata") {
            let field = value.trim().strip_prefix('"')?.strip_suffix('"')?;
            if resource.replace(field).is_some() {
                return None;
            }
        }
    }
    resource.filter(|_| !quoted && !escaped)
}

#[derive(Serialize)]
struct PublicRegistration<'a> {
    client_name: &'static str,
    redirect_uris: [&'a str; 1],
    grant_types: [&'static str; 2],
    response_types: [&'static str; 1],
    token_endpoint_auth_method: &'static str,
    resource: &'a str,
}

#[derive(Deserialize)]
struct RegisteredClient {
    client_id: String,
    client_secret: Option<Secret>,
}

#[derive(Deserialize)]
struct TokenReply {
    access_token: Secret,
    token_type: String,
    refresh_token: Option<Secret>,
    expires_in: u64,
    resource: Option<String>,
}

#[derive(Deserialize, Serialize)]
pub struct AccessGrant {
    issuer: String,
    resource: String,
    token_url: String,
    client_id: String,
    access_token: Secret,
    refresh_token: Secret,
    expires_at: u64,
}

impl AccessGrant {
    /// Return the bearer handled by the control-plane transport.
    #[must_use]
    pub fn access(&self) -> Secret {
        self.access_token.clone()
    }

    /// Check whether the saved bearer has expired.
    ///
    /// # Errors
    /// Returns an error if wall-clock time is unavailable.
    pub fn expires(&self, ctx: &Ctx) -> Result<bool, AccessOAuthError> {
        Ok(wall_seconds(ctx)? >= self.expires_at)
    }

    /// Check the authority and saved grant against this endpoint.
    ///
    /// # Errors
    /// Returns an error if the grant does not match the endpoint.
    pub fn verify_resource(&self, endpoint: &str) -> Result<(), AccessOAuthError> {
        let issuer = trusted_issuer(&self.issuer)?;
        same_origin(&issuer, &self.token_url)?;
        if secure_url(&self.resource)? != secure_url(endpoint)?
            || !opaque_token(&self.access_token)
            || !opaque_token(&self.refresh_token)
        {
            return Err(AccessOAuthError::Metadata);
        }
        Ok(())
    }
}

fn wall_seconds(ctx: &Ctx) -> Result<u64, AccessOAuthError> {
    ctx.try_clock()
        .ok_or(AccessOAuthError::Environment)?
        .wall_now()
        .duration_since(foundation_compact::SystemTime::UNIX_EPOCH)
        .map(|duration| duration.as_secs())
        .map_err(|_| AccessOAuthError::Environment)
}

fn form(values: &[(&str, &str)]) -> String {
    url::form_urlencoded::Serializer::new(String::new())
        .extend_pairs(values.iter().copied())
        .finish()
}

fn opaque_token(token: &Secret) -> bool {
    token.expose().starts_with("oauth:")
        && token.expose().len() > "oauth:".len()
        && token.expose().bytes().all(|byte| byte.is_ascii_graphic())
}

fn pkce(ctx: &Ctx) -> Result<(Secret, String, Secret), AccessOAuthError> {
    use foundation_compact::rng::Rng as _;

    let source = ctx.try_rng().ok_or(AccessOAuthError::Environment)?;
    let mut rng = source.lock().map_err(|_| AccessOAuthError::Environment)?;
    let mut bytes = zeroize::Zeroizing::new([0; 32]);
    rng.fill_bytes(&mut *bytes);
    let state = Secret::new(URL_SAFE_NO_PAD.encode(*bytes));
    loop {
        rng.fill_bytes(&mut *bytes);
        let verifier = Secret::new(URL_SAFE_NO_PAD.encode(*bytes));
        let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.expose().as_bytes()));
        // Cloudflare's authorization server requires an alphanumeric first byte.
        if challenge.as_bytes()[0].is_ascii_alphanumeric() {
            return Ok((verifier, challenge, state));
        }
    }
}

/// A registered public OAuth client with one pending authorization.
pub struct AuthorizationRequest {
    grant: AccessGrantSeed,
    redirect: Url,
    verifier: Secret,
    state: Secret,
    url: Url,
}

struct AccessGrantSeed {
    resource: AccessResource,
    token: Url,
    client_id: String,
}

impl AuthorizationRequest {
    /// Returns the secure URL that the browser opens.
    #[must_use]
    pub fn authorization_url(&self) -> &Url {
        &self.url
    }

    /// Returns the exact redirect registered with the provider.
    #[must_use]
    pub fn redirect(&self) -> &Url {
        &self.redirect
    }

    /// Return the redirect verifier for the platform callback adapter.
    #[must_use]
    pub fn callback(&self) -> AuthorizationCallback {
        AuthorizationCallback {
            redirect: self.redirect.clone(),
            state: self.state.clone(),
        }
    }
}

/// Verify the expected redirect without giving the adapter the exchange verifier.
pub struct AuthorizationCallback {
    redirect: Url,
    state: Secret,
}

impl AuthorizationCallback {
    /// Verifies callback target and state, then returns its one-use code.
    ///
    /// # Errors
    /// Rejects altered redirects, missing or duplicate values, and provider refusal.
    pub fn callback_code(&self, value: &Secret) -> Result<Secret, AccessOAuthError> {
        let mut callback = Url::parse(value.expose()).map_err(|_| AccessOAuthError::Callback)?;
        let mut state = None;
        let mut code = None;
        let mut refused = false;
        for (key, value) in callback.query_pairs() {
            match key.as_ref() {
                "state" if state.is_none() => state = Some(Secret::new(value.into_owned())),
                "code" if code.is_none() => code = Some(Secret::new(value.into_owned())),
                "error" if !refused => refused = true,
                "state" | "code" | "error" => return Err(AccessOAuthError::Callback),
                _ => {}
            }
        }
        callback.set_query(None);
        if callback != self.redirect || !state.is_some_and(|state| state.ct_eq(&self.state)) {
            return Err(AccessOAuthError::Callback);
        }
        if refused && code.is_none() {
            return Err(AccessOAuthError::Reauthenticate);
        }
        code.filter(|code| !refused && !code.expose().is_empty())
            .ok_or(AccessOAuthError::Callback)
    }
}

/// Opens an authorization URL and receives the redirect on the client platform.
/// The returned secret contains the full callback URL, including its one-use code.
#[cfg_attr(target_family = "wasm", async_trait::async_trait(?Send))]
#[cfg_attr(not(target_family = "wasm"), async_trait::async_trait)]
pub trait AccessBrowser {
    /// Open the browser and wait for the platform to receive the redirect.
    ///
    /// # Errors
    /// Returns an error if the browser cannot start or the redirect is unavailable.
    async fn open_and_wait(
        &self,
        ctx: &Ctx,
        request: &AuthorizationRequest,
    ) -> Result<Secret, AccessOAuthError>;
}

pub struct AccessClient {
    http: Arc<dyn HttpClient>,
    response_limit: usize,
    diagnostic_limit: usize,
    provisioning_readiness: Option<(std::time::Duration, std::time::Duration)>,
}

impl AccessClient {
    /// Use the injected HTTP client and the maximum metadata or token response size.
    /// Configure the HTTP client to reject redirects.
    /// The exchange diagnostic keeps the first 256 response bytes.
    #[must_use]
    pub fn new(http: Arc<dyn HttpClient>, response_limit: usize) -> Self {
        Self {
            http,
            response_limit,
            diagnostic_limit: DEFAULT_DIAGNOSTIC_LIMIT,
            provisioning_readiness: None,
        }
    }

    /// Set the maximum response body bytes in an exchange diagnostic.
    ///
    /// The default is 256 bytes. The diagnostic redacts every secret value.
    #[must_use]
    pub fn with_diagnostic_limit(mut self, limit: usize) -> Self {
        self.diagnostic_limit = limit;
        self
    }

    /// Ask the protected Worker to identify its verified caller and application.
    ///
    /// # Errors
    /// Returns an error for a different endpoint, a denied session, or a malformed response.
    pub async fn personal_session(
        &self,
        endpoint: &str,
        grant: &AccessGrant,
    ) -> Result<super::personal_host::PersonalHostSession, AccessOAuthError> {
        grant.verify_resource(endpoint)?;
        let url = secure_url(endpoint)?
            .join(super::personal_host::SESSION_PATH)
            .map_err(|_| AccessOAuthError::Metadata)?;
        let request = PreparedRequestBuilder::get(url.as_str())
            .map_err(|_| AccessOAuthError::Metadata)?
            .header(
                SimpleHeader::AUTHORIZATION,
                foundation_auth::bearer_header(&grant.access()),
            );
        let reply = self.request(request).await?;
        let session: super::personal_host::PersonalHostSession =
            serde_json::from_slice(&reply.bytes).map_err(|_| AccessOAuthError::Metadata)?;
        if session.application.is_empty()
            || session.audience.is_empty()
            || !super::personal_host::valid_email(&session.signed_in_email)
        {
            return Err(AccessOAuthError::Metadata);
        }
        Ok(session)
    }

    #[cfg(all(feature = "control", feature = "managed-oauth"))]
    pub(crate) async fn grant_email(
        &self,
        endpoint: &str,
        bearer: &Secret,
        email: &str,
    ) -> Result<(), AccessOAuthError> {
        use super::personal_host::{valid_email, PersonalGrant, GRANT_PATH};
        if !valid_email(email) {
            return Err(AccessOAuthError::Metadata);
        }
        let url = secure_url(endpoint)?
            .join(GRANT_PATH)
            .map_err(|_| AccessOAuthError::Metadata)?;
        let target = PersonalGrant {
            email: email.to_ascii_lowercase(),
        };
        let request = PreparedRequestBuilder::post(url.as_str())
            .map_err(|_| AccessOAuthError::Metadata)?
            .header(
                SimpleHeader::AUTHORIZATION,
                foundation_auth::bearer_header(bearer),
            )
            .header(SimpleHeader::CONTENT_TYPE, "application/json")
            .body_text(serde_json::to_string(&target).map_err(|_| AccessOAuthError::Metadata)?);
        let reply: PersonalGrant = serde_json::from_slice(&self.request(request).await?.bytes)
            .map_err(|_| AccessOAuthError::Exchange)?;
        if reply != target {
            return Err(AccessOAuthError::Exchange);
        }
        Ok(())
    }

    /// Wait for Access to answer after the provider confirms a fresh protected deployment.
    #[must_use]
    pub fn with_protected_provisioning(mut self, limits: &super::limits::SandboxLimits) -> Self {
        self.provisioning_readiness = Some((limits.create_deadline(), limits.start_retry_backoff));
        self
    }

    async fn discovery_head(
        &self,
        endpoint: &str,
    ) -> Result<SimpleResponse<SendSafeBody>, AccessOAuthError> {
        self.http
            .send_async(
                PreparedRequestBuilder::new(SimpleMethod::HEAD, endpoint)
                    .map_err(|_| AccessOAuthError::Metadata)?
                    .build(),
            )
            .await
            .map_err(|error| AccessOAuthError::ExchangeTransport {
                reason: bounded_message(&error.to_string(), self.diagnostic_limit),
            })
    }

    async fn discovery_challenge(
        &self,
        ctx: &Ctx,
        endpoint: &str,
    ) -> Result<SimpleResponse<SendSafeBody>, AccessOAuthError> {
        use futures::future::{select, Either};

        let Some((timeout, backoff)) = self.provisioning_readiness else {
            return self.discovery_head(endpoint).await;
        };

        let clock = ctx.try_clock().ok_or(AccessOAuthError::Environment)?;
        let timer = ctx.try_timer().map_err(|_| AccessOAuthError::Environment)?;
        let deadline = clock.now() + timeout;
        let mut expired = timer.sleep_until(ctx.clone(), deadline);
        loop {
            if clock.now() >= deadline {
                return Err(AccessOAuthError::MissingChallenge);
            }
            let head = self.discovery_head(endpoint);
            let challenge = match select(Box::pin(head), expired.as_mut()).await {
                Either::Left((response, _)) => response?,
                Either::Right(_) => return Err(AccessOAuthError::MissingChallenge),
            };
            if challenge.get_status() != Status::NotFound || backoff.is_zero() {
                return Ok(challenge);
            }
            let retry = (clock.now() + backoff).min(deadline);
            timer.sleep_until(ctx.clone(), retry).await;
        }
    }

    async fn discover(
        &self,
        ctx: &Ctx,
        endpoint: &str,
    ) -> Result<AccessResource, AccessOAuthError> {
        let origin = secure_url(endpoint)?;
        let challenge = self.discovery_challenge(ctx, endpoint).await?;
        if challenge.get_status().into_usize() != 401 {
            return Err(AccessOAuthError::MissingChallenge);
        }
        let headers = challenge
            .get_headers_ref()
            .get(&SimpleHeader::WWW_AUTHENTICATE)
            .ok_or(AccessOAuthError::MissingChallenge)?;
        let mut metadata = headers
            .iter()
            .filter_map(|header| challenge_metadata(header));
        let url = metadata.next().ok_or(AccessOAuthError::MissingChallenge)?;
        if metadata.next().is_some() {
            return Err(AccessOAuthError::Metadata);
        }
        let url = same_origin(&origin, url)?;
        let document = self.get_bytes(&url).await?;
        AccessResource::verify(endpoint, &document)
    }

    /// Discover the authorization server and register a public client.
    ///
    /// # Errors
    /// Returns an error if discovery, verification, or registration fails.
    pub async fn begin(
        &self,
        ctx: &Ctx,
        endpoint: &str,
        redirect: Url,
    ) -> Result<AuthorizationRequest, AccessOAuthError> {
        validate_redirect(&redirect)?;
        let resource = self.discover(ctx, endpoint).await?;
        let bytes = self
            .get_bytes(&resource.authorization_metadata_url())
            .await?;
        let document: AuthorityMetadata =
            serde_json::from_slice(&bytes).map_err(|_| AccessOAuthError::Metadata)?;
        let authority = document.verify(&resource)?;
        let registration = PublicRegistration {
            client_name: "ewe_sandbox",
            redirect_uris: [redirect.as_str()],
            grant_types: ["authorization_code", "refresh_token"],
            response_types: ["code"],
            token_endpoint_auth_method: "none",
            resource: resource.resource_id(),
        };
        let registered: RegisteredClient = self
            .post(
                &authority.register,
                "application/json",
                serde_json::to_string(&registration).map_err(|_| AccessOAuthError::Metadata)?,
            )
            .await?;
        if registered.client_id.is_empty() || registered.client_secret.is_some() {
            return Err(AccessOAuthError::Metadata);
        }
        let (verifier, challenge, state) = pkce(ctx)?;
        let mut url = authority.authorize;
        url.query_pairs_mut()
            .append_pair("client_id", &registered.client_id)
            .append_pair("redirect_uri", redirect.as_str())
            .append_pair("response_type", "code")
            .append_pair("code_challenge", &challenge)
            .append_pair("code_challenge_method", "S256")
            .append_pair("state", state.expose())
            .append_pair("resource", resource.resource_id());
        Ok(AuthorizationRequest {
            grant: AccessGrantSeed {
                resource,
                token: authority.token,
                client_id: registered.client_id,
            },
            redirect,
            verifier,
            state,
            url,
        })
    }

    /// Exchange a verified browser callback for a grant.
    ///
    /// # Errors
    /// Returns an error if the callback is invalid or the provider refuses the exchange.
    pub async fn exchange(
        &self,
        ctx: &Ctx,
        pending: AuthorizationRequest,
        callback: Secret,
    ) -> Result<AccessGrant, AccessOAuthError> {
        let code = pending.callback().callback_code(&callback)?;
        let seed = pending.grant;
        let reply = self
            .token(
                &seed.token,
                &[
                    ("grant_type", "authorization_code"),
                    ("client_id", &seed.client_id),
                    ("redirect_uri", pending.redirect.as_str()),
                    ("code", code.expose()),
                    ("code_verifier", pending.verifier.expose()),
                    ("resource", seed.resource.resource_id()),
                ],
            )
            .await?;
        let (access_token, refresh_token, expires_at) =
            validated_tokens(ctx, &seed.resource.resource, reply, None)?;
        Ok(AccessGrant {
            issuer: seed.resource.issuer.to_string(),
            resource: seed.resource.resource_id().to_owned(),
            token_url: seed.token.to_string(),
            client_id: seed.client_id,
            access_token,
            refresh_token,
            expires_at,
        })
    }

    /// Complete the browser authorization on the current client platform.
    ///
    /// # Errors
    /// Returns an error if authorization or exchange fails.
    pub async fn authorize(
        &self,
        ctx: &Ctx,
        endpoint: &str,
        redirect: Url,
        browser: &impl AccessBrowser,
    ) -> Result<AccessGrant, AccessOAuthError> {
        let request = self.begin(ctx, endpoint, redirect).await?;
        let callback = browser.open_and_wait(ctx, &request).await?;
        self.exchange(ctx, request, callback).await
    }

    /// Renew an expired grant with the verified authorization server.
    ///
    /// # Errors
    /// Returns an error if the issuer or grant is invalid, or renewal fails.
    pub async fn refresh(
        &self,
        ctx: &Ctx,
        mut grant: AccessGrant,
    ) -> Result<AccessGrant, AccessOAuthError> {
        let issuer = trusted_issuer(&grant.issuer)?;
        let token = same_origin(&issuer, &grant.token_url)?;
        let resource = secure_url(&grant.resource)?;
        let reply = self
            .token(
                &token,
                &[
                    ("grant_type", "refresh_token"),
                    ("client_id", &grant.client_id),
                    ("refresh_token", grant.refresh_token.expose()),
                    ("resource", grant.resource.as_str()),
                ],
            )
            .await?;
        (grant.access_token, grant.refresh_token, grant.expires_at) =
            validated_tokens(ctx, &resource, reply, Some(grant.refresh_token))?;
        Ok(grant)
    }

    async fn token(
        &self,
        url: &Url,
        fields: &[(&str, &str)],
    ) -> Result<TokenReply, AccessOAuthError> {
        self.post(url, "application/x-www-form-urlencoded", form(fields))
            .await
    }

    async fn get_bytes(&self, url: &Url) -> Result<zeroize::Zeroizing<Vec<u8>>, AccessOAuthError> {
        Ok(self
            .request(
                PreparedRequestBuilder::get(url.as_str())
                    .map_err(|_| AccessOAuthError::Metadata)?,
            )
            .await?
            .bytes)
    }

    async fn post<T: DeserializeOwned>(
        &self,
        url: &Url,
        content_type: &str,
        body: String,
    ) -> Result<T, AccessOAuthError> {
        let reply = self
            .request(
                PreparedRequestBuilder::post(url.as_str())
                    .map_err(|_| AccessOAuthError::Metadata)?
                    .header(SimpleHeader::CONTENT_TYPE, content_type)
                    .body_text(body),
            )
            .await?;
        serde_json::from_slice(&reply.bytes).map_err(|error| AccessOAuthError::ExchangeResponse {
            status: reply.status,
            detail: format!(
                "{error}; body: {}",
                redacted_excerpt(&reply.bytes, self.diagnostic_limit)
            ),
        })
    }

    async fn request(&self, request: PreparedRequestBuilder) -> Result<Reply, AccessOAuthError> {
        let response = self
            .http
            .send_async(
                request
                    .header(SimpleHeader::ACCEPT, "application/json")
                    .build(),
            )
            .await
            .map_err(|error| AccessOAuthError::ExchangeTransport {
                reason: bounded_message(&error.to_string(), self.diagnostic_limit),
            })?;
        let status = response.get_status().into_usize();
        let success = (200..300).contains(&status);
        let limit = if success {
            self.response_limit
        } else {
            self.response_limit.max(self.diagnostic_limit)
        };
        let mut stream = response.take_async_body();
        let mut bytes = zeroize::Zeroizing::new(Vec::new());
        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(|error| AccessOAuthError::ExchangeTransport {
                reason: bounded_message(&error.to_string(), self.diagnostic_limit),
            })?;
            let remaining = limit.saturating_sub(bytes.len());
            if chunk.len() > remaining {
                if success {
                    return Err(AccessOAuthError::Exchange);
                }
                bytes.extend_from_slice(&chunk[..remaining]);
                break;
            }
            bytes.extend_from_slice(&chunk);
        }
        if !success {
            let detail = redacted_excerpt(&bytes, self.diagnostic_limit);
            tracing::debug!(
                status,
                detail = %detail,
                "the Cloudflare Access OAuth response failed"
            );
            return Err(if matches!(status, 400 | 401 | 403) {
                AccessOAuthError::ReauthenticateResponse { status, detail }
            } else {
                AccessOAuthError::ExchangeResponse { status, detail }
            });
        }
        Ok(Reply { status, bytes })
    }
}

/// One bounded HTTP response used for an OAuth metadata or token request.
struct Reply {
    status: usize,
    bytes: zeroize::Zeroizing<Vec<u8>>,
}

fn validated_tokens(
    ctx: &Ctx,
    resource: &Url,
    reply: TokenReply,
    previous: Option<Secret>,
) -> Result<(Secret, Secret, u64), AccessOAuthError> {
    if let Some(returned) = &reply.resource {
        if &secure_url(returned)? != resource {
            return Err(AccessOAuthError::Metadata);
        }
    }
    let Some(refresh) = reply.refresh_token.clone().or(previous) else {
        return Err(exchange_rejected(
            &reply,
            "the token response has no refresh token",
        ));
    };
    if !reply.token_type.eq_ignore_ascii_case("bearer") {
        return Err(exchange_rejected(&reply, "the token type is not bearer"));
    }
    if !opaque_token(&reply.access_token) {
        return Err(exchange_rejected(
            &reply,
            "the access token is not an opaque oauth token",
        ));
    }
    if !opaque_token(&refresh) {
        return Err(exchange_rejected(
            &reply,
            "the refresh token is not an opaque oauth token",
        ));
    }
    if reply.expires_in == 0 {
        return Err(exchange_rejected(
            &reply,
            "the access token expires immediately",
        ));
    }
    let expires = wall_seconds(ctx)?
        .checked_add(reply.expires_in)
        .ok_or(AccessOAuthError::Exchange)?;
    Ok((reply.access_token, refresh, expires))
}

/// Build a redacted diagnostic for a token reply that failed validation.
fn exchange_rejected(reply: &TokenReply, reason: &str) -> AccessOAuthError {
    AccessOAuthError::ExchangeResponse {
        status: 200,
        detail: format!(
            "{reason}; token_type={:?}, access_token_opaque={}, refresh_token_present={}, expires_in={}",
            sanitized_text(&reply.token_type, 64),
            opaque_token(&reply.access_token),
            reply.refresh_token.is_some(),
            reply.expires_in
        ),
    }
}

/// Return a printable, redacted excerpt of a response body.
fn redacted_excerpt(body: &[u8], limit: usize) -> String {
    let text = match serde_json::from_slice::<serde_json::Value>(body) {
        Ok(mut value) => {
            redact_value(&mut value);
            serde_json::to_string(&value).unwrap_or_default()
        }
        Err(_) => scrub_text(&String::from_utf8_lossy(body)),
    };
    let excerpt = sanitized_text(&text, limit);
    if excerpt.is_empty() {
        "[empty]".to_owned()
    } else {
        excerpt
    }
}

/// Redact and bound a free-form diagnostic message.
fn bounded_message(text: &str, limit: usize) -> String {
    sanitized_text(&scrub_text(text), limit)
}

/// Replace secret values in a JSON document with a placeholder.
fn redact_value(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::Object(fields) => {
            for (key, field) in fields {
                if sensitive_key(key) {
                    *field = serde_json::Value::String("[redacted]".to_owned());
                } else {
                    redact_value(field);
                }
            }
        }
        serde_json::Value::Array(items) => {
            for item in items {
                redact_value(item);
            }
        }
        serde_json::Value::String(text) if looks_like_secret(text) => {
            "[redacted]".clone_into(text);
        }
        _ => {}
    }
}

/// Return true when a JSON field name holds a token or other secret.
fn sensitive_key(key: &str) -> bool {
    let normalized: String = key
        .chars()
        .filter(|character| !matches!(character, '-' | '_'))
        .flat_map(char::to_lowercase)
        .collect();
    matches!(
        normalized.as_str(),
        "accesstoken"
            | "refreshtoken"
            | "idtoken"
            | "token"
            | "code"
            | "codeverifier"
            | "clientsecret"
            | "secret"
            | "state"
            | "authorization"
            | "password"
    )
}

/// Return true when a string looks like a bearer, access, or refresh token.
fn looks_like_secret(text: &str) -> bool {
    let long_token = text.len() >= 40
        && text.chars().all(|character| {
            character.is_ascii_alphanumeric()
                || matches!(character, '-' | '_' | '.' | '~' | '+' | '/' | '=')
        });
    text.starts_with("oauth:") || text.starts_with("eyJ") || long_token
}

/// Replace long token-like runs in unstructured text.
fn scrub_text(text: &str) -> String {
    let mut output = String::with_capacity(text.len());
    let mut run = String::new();
    for character in text.chars() {
        if character.is_ascii_alphanumeric()
            || matches!(character, '-' | '_' | '.' | '~' | '+' | '/' | '=' | ':')
        {
            run.push(character);
        } else {
            flush_run(&mut run, &mut output);
            output.push(character);
        }
    }
    flush_run(&mut run, &mut output);
    output
}

fn flush_run(run: &mut String, output: &mut String) {
    if run.len() >= 40 || run.starts_with("oauth:") || run.starts_with("eyJ") {
        output.push_str("[redacted]");
    } else {
        output.push_str(run);
    }
    run.clear();
}

/// Keep only printable ASCII and a bounded number of bytes.
fn sanitized_text(text: &str, limit: usize) -> String {
    let mut output = String::with_capacity(text.len().min(limit));
    for character in text.chars() {
        let character = if character.is_ascii_graphic() || character == ' ' {
            character
        } else {
            '.'
        };
        if output.len() + 1 > limit {
            break;
        }
        output.push(character);
    }
    output
}
