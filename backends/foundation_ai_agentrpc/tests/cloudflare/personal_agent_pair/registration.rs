use std::path::PathBuf;
use std::sync::Arc;

use foundation_auth::bearer_header;
use foundation_context::Ctx;
use foundation_netio::shared::http::SimpleHeader;
use foundation_netio::{HttpClientBuilder, PreparedRequestBuilder};
use foundation_sandbox::host_client::personal_access::ManagedAccessCredentials;
use foundation_sandbox::host_client::{
    FileHostCredentials, FileHostRegistry, HostCredentialStore, HostCredentials, HostEndpoint,
    HostRegistry, RegisteredHost,
};
use foundation_sandbox::native::host::native_host_file_system;
use foundation_sandbox::shared::{
    limits::SandboxLimits,
    managed_oauth::AccessClient,
    personal_host::{PersonalHostSession, SESSION_PATH},
    worker_workload::WorkerPublicationDestination,
};

use super::{Owner, ProofResult, http, require, value};

struct Registration {
    root: PathBuf,
    record: RegisteredHost,
    credentials: Arc<dyn HostCredentialStore>,
    expected_text: String,
}

impl Registration {
    async fn load(ctx: &Ctx, owner: &str) -> ProofResult<Self> {
        let root = PathBuf::from(value(owner, "REGISTRY_DIR")?);
        require(
            root.is_absolute(),
            "use an absolute path to the owner registry",
        )?;
        let root = root.canonicalize().map_err(|_| "open the owner registry")?;
        let files = native_host_file_system()
            .map_err(|_| "open the native filesystem")?
            .scope_directory_async(root.clone())
            .await
            .map_err(|_| "open the owner registry")?;
        let alias = value(owner, "ALIAS")?
            .parse()
            .map_err(|_| "use a valid owner alias")?;
        let record = FileHostRegistry::new(ctx, files.clone())
            .host(&alias)
            .await
            .map_err(|_| "resolve a dedicated personal registration without ambiguity")?;
        let credentials = Arc::new(FileHostCredentials::new(files, &SandboxLimits::default()));
        Ok(Self {
            root,
            record,
            credentials,
            expected_text: value(owner, "EXPECTED_TEXT")?,
        })
    }

    fn endpoint(&self) -> ProofResult<(&str, &PersonalHostSession)> {
        let HostEndpoint::CloudflarePersonal { url, session } = &self.record.registration.endpoint
        else {
            return Err("select a saved personal Access registration");
        };
        require(
            session.host.owner() == session.signed_in_email,
            "select the owner sign-in for this disposable Worker",
        )?;
        WorkerPublicationDestination::verify_plane(&session.host, &self.record.identity, url)
            .map_err(|_| "verify the saved Worker origin and control-plane binding")?;
        Ok((url.trim_end_matches('/'), session))
    }

    async fn client(&self, ctx: &Ctx) -> ProofResult<Owner> {
        let (url, session) = self.endpoint()?;
        let limits = SandboxLimits::default();
        let access = AccessClient::new(http(), limits.max_error_message);
        let credentials =
            ManagedAccessCredentials::new(ctx.clone(), self.credentials.clone(), access);
        let saved = &self.record.registration;
        let bearer = credentials
            .read_for(&saved.endpoint, &saved.credential)
            .await
            .map_err(|_| "resolve the saved Access sign-in for its verified origin")?;
        let authorization = bearer_header(&bearer);
        verify_session(url, session, &authorization, &limits).await?;
        Owner::new(
            url,
            "Authorization",
            authorization,
            self.expected_text.clone(),
        )
    }
}

async fn verify_session(
    url: &str,
    expected: &PersonalHostSession,
    authorization: &str,
    limits: &SandboxLimits,
) -> ProofResult<()> {
    let max_body =
        u64::try_from(limits.max_error_message).map_err(|_| "set the session size limit")?;
    let http = HttpClientBuilder::new()
        .expect_continue(false)
        .max_redirects(0)
        .read_timeout(limits.rpc_timeout)
        .max_body_size(Some(max_body))
        .build();
    let request = PreparedRequestBuilder::get(&format!("{url}{SESSION_PATH}"))
        .map_err(|_| "build the owner session request")?
        .header(SimpleHeader::AUTHORIZATION, authorization)
        .build();
    let response = http
        .send_async(request)
        .await
        .map_err(|_| "read the authenticated owner session")?;
    require(
        response.get_status().into_usize() == 200,
        "the owner session must be authorized",
    )?;
    let bytes = foundation_netio::shared::client::body_reader::collect_bytes_async(
        response.take_async_body(),
    )
    .await
    .map_err(|_| "read the verified owner session body")?;
    let actual: PersonalHostSession =
        serde_json::from_slice(&bytes).map_err(|_| "decode the owner session")?;
    require(
        &actual == expected,
        "the Worker must return the exact saved owner and Access application",
    )
}

pub(super) async fn owners(ctx: &Ctx) -> ProofResult<(Owner, Owner)> {
    let first = Registration::load(ctx, "A").await?;
    let second = Registration::load(ctx, "B").await?;
    let (first_url, first_session) = first.endpoint()?;
    let (second_url, second_session) = second.endpoint()?;
    require(
        first.root != second.root
            && first_url != second_url
            && first_session.host.account() == second_session.host.account()
            && first_session.host.owner() != second_session.host.owner()
            && first_session.application != second_session.application
            && first_session.audience != second_session.audience,
        "use two owner profiles and two Access applications in the approved account",
    )?;
    Ok((first.client(ctx).await?, second.client(ctx).await?))
}
