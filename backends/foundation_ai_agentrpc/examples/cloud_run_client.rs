//! Send a streamed turn to each of two Cloud Run agent services.

use std::{error::Error, io::Write, sync::Arc, time::Duration};

use foundation_ai_agentrpc::proto::v1::{
    __buffa::oneof::turn_event::Event, agent_service::AgentServiceClient, ChatRequest,
    CreateInstanceRequest, DestroyInstanceRequest, GetCapabilitiesRequest, ModelKind,
};
use foundation_connectrpc::{ClientOptions, Code, H1Transport, Request, RpcCtx};
use foundation_context::Ctx;
use foundation_core::valtron::valtron;
use foundation_netio::{netcap::ssl::SSLConnector, shared::http::SimpleHeader, HttpClientBuilder};
use sha2::{Digest, Sha256};
use url::Url;

type DemoResult<T> = Result<T, Box<dyn Error + Send + Sync>>;

#[valtron]
async fn main() {
    if let Err(error) = run().await {
        eprintln!("cloud-run-client: {error}");
        std::process::exit(1);
    }
}

async fn run() -> DemoResult<()> {
    let timeout = Duration::from_secs(std::env::var("EWE_REQUEST_TIMEOUT")?.parse()?);
    let max_tokens = std::env::var("EWE_MAX_TOKENS")?.parse()?;
    let run_id = std::env::var("EWE_RUN_ID")?;
    let url_a = Url::parse(&std::env::var("EWE_URL_A")?)?;
    let url_b = Url::parse(&std::env::var("EWE_URL_B")?)?;
    let token_a = std::env::var("EWE_TOKEN_A")?;
    let token_b = std::env::var("EWE_TOKEN_B")?;
    if url_a.origin() == url_b.origin()
        || token_a == token_b
        || token_a.is_empty()
        || token_b.is_empty()
    {
        return Err(
            "two distinct service hosts and two distinct bearer tokens are required".into(),
        );
    }
    let identity_a = std::env::var("EWE_ID_TOKEN_A")?;
    let identity_b = std::env::var("EWE_ID_TOKEN_B")?;
    if identity_a.is_empty() || identity_b.is_empty() {
        return Err("both ingress identity tokens are required".into());
    }
    let ctx = Ctx::try_host()?;
    foundation_core::env::install(&ctx, foundation_core::env::system)?;
    let mut http = HttpClientBuilder::new();
    if let Ok(fingerprint) = std::env::var("EWE_INGRESS_CERT_SHA256") {
        let config = foundation_auth::mtls::client_config_pinned_default(&fingerprint)?;
        http = http.with_tls_connector(SSLConnector::with_config(config));
    }
    let transport = Arc::new(H1Transport::new(http.build()));
    let demo = Demo {
        transport,
        ctx,
        run_id,
        timeout,
        max_tokens,
    };
    let answer_a = demo
        .chat(&url_a, &identity_a, &token_a, &token_b, "amber")
        .await?;
    let answer_b = demo
        .chat(&url_b, &identity_b, &token_b, &token_a, "indigo")
        .await?;
    if answer_a == answer_b {
        return Err("the two services returned identical answers".into());
    }
    Ok(())
}

struct Demo {
    transport: Arc<H1Transport>,
    ctx: Ctx,
    run_id: String,
    timeout: Duration,
    max_tokens: u32,
}

impl Demo {
    async fn chat(
        &self,
        url: &Url,
        identity: &str,
        token: &str,
        wrong_token: &str,
        label: &str,
    ) -> DemoResult<sha2::digest::Output<Sha256>> {
        if url.scheme() != "https"
            || !url.username().is_empty()
            || url.password().is_some()
            || url.path() != "/"
            || url.query().is_some()
            || url.fragment().is_some()
        {
            return Err("service address must be an HTTPS origin".into());
        }
        let rpc = || RpcCtx::client(self.ctx.clone()).with_deadline(self.timeout);
        let options = ClientOptions::new().with_connect().with_header(
            SimpleHeader::custom("X-Serverless-Authorization"),
            format!("Bearer {identity}"),
        );
        for bearer in [None, Some(wrong_token)] {
            let mut bad_options = options.clone();
            if let Some(token) = bearer {
                bad_options =
                    bad_options.with_header(SimpleHeader::AUTHORIZATION, format!("Bearer {token}"));
            }
            let denied =
                AgentServiceClient::new(self.transport.clone(), url.as_str(), bad_options)?;
            match denied
                .get_capabilities(rpc(), Request::new(GetCapabilitiesRequest::default()))
                .await
            {
                Err(error) if error.current_context().code() == Code::Unauthenticated => {}
                Err(error) => return Err(error.into()),
                Ok(_) => {
                    return Err("service accepts a missing or incorrect application token".into())
                }
            }
        }
        let client = AgentServiceClient::new(
            self.transport.clone(),
            url.as_str(),
            options.with_header(SimpleHeader::AUTHORIZATION, format!("Bearer {token}")),
        )?;
        let model = format!("openrouter-{label}");
        let capabilities = client
            .get_capabilities(rpc(), Request::new(GetCapabilitiesRequest::default()))
            .await?
            .msg;
        if !capabilities
            .models
            .iter()
            .any(|entry| entry.name == model && entry.kind == ModelKind::MODEL_KIND_API)
        {
            return Err(format!("{url} does not report the expected model {model}").into());
        }
        let instance = format!("demo-{}", self.run_id);
        client
            .create_instance(
                rpc(),
                Request::new(CreateInstanceRequest {
                    name: instance.clone(),
                    model,
                    max_tokens: Some(self.max_tokens),
                    ..Default::default()
                }),
            )
            .await?;
        println!("{url}");
        let answer = read_answer(&client, rpc(), &instance, label).await;
        let destroyed = client
            .destroy_instance(
                rpc(),
                Request::new(DestroyInstanceRequest {
                    name: instance,
                    ..Default::default()
                }),
            )
            .await;
        match (answer, destroyed) {
            (Ok(digest), Ok(_)) => Ok(digest),
            (Err(answer), Err(cleanup)) => {
                Err(format!("{answer}. Instance cleanup also failed. {cleanup}").into())
            }
            (Err(error), _) => Err(error),
            (Ok(_), Err(error)) => Err(error.into()),
        }
    }
}

async fn read_answer(
    client: &AgentServiceClient,
    ctx: RpcCtx,
    instance: &str,
    label: &str,
) -> DemoResult<sha2::digest::Output<Sha256>> {
    let mut stream = client
        .chat_stream(
            ctx,
            Request::new(ChatRequest {
                instance: instance.to_owned(),
                prompt: format!("Reply with exactly this sentence: OpenRouter serves {label}."),
                ..Default::default()
            }),
        )
        .await?;
    let provider = b"OpenRouter";
    let mut matched = 0;
    let mut digest = Sha256::new();
    let mut done = false;
    while let Some(event) = stream.receive().await? {
        match event.event {
            Some(Event::Text(text)) => {
                digest.update(text.as_bytes());
                for byte in text.bytes() {
                    if matched == provider.len() {
                        break;
                    }
                    if byte == provider[matched] {
                        matched += 1;
                    } else {
                        matched = usize::from(byte == provider[0]);
                    }
                }
                print!("{text}");
                std::io::stdout().flush()?;
            }
            Some(Event::Done(_)) => done = true,
            Some(Event::Failed(error)) => return Err(error.message.into()),
            _ => {}
        }
    }
    println!();
    if !done || matched != provider.len() {
        return Err("the stream must finish with an answer that names OpenRouter".into());
    }
    Ok(digest.finalize())
}
