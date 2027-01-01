//! Check two authorized personal `AgentService` routes.
//! See the sandbox guide `cloudflare/how-to-verify-paired-personal-agent-workers.md`.

mod registration;

use std::sync::Arc;

use foundation_ai_agentrpc::proto::v1::{self as pb, agent_service::AgentServiceClient};
use foundation_connectrpc::{ClientOptions, H1Transport, Request, RpcCtx};
use foundation_context::Ctx;
use foundation_netio::{DynNetClient, HttpClientBuilder};
use foundation_sandbox::shared::{ids::SandboxId, limits::SandboxLimits};

const MODEL: &str = "pair-fixture";
const FIRST_PROMPT: &str = "paired-owner-a-first";
const SECOND_PROMPT: &str = "paired-owner-b-first";
const REPEAT_PROMPT: &str = "paired-owner-a-second";

type ProofResult<T> = Result<T, &'static str>;

struct Owner {
    client: AgentServiceClient,
    expected: String,
}

impl Owner {
    fn new(endpoint: &str, header: &str, value: String, expected: String) -> ProofResult<Self> {
        let options = ClientOptions::new()
            .with_connect()
            .with_header(header.to_owned(), value);
        let client = AgentServiceClient::new(Arc::new(H1Transport::new(http())), endpoint, options)
            .map_err(|_| "build a client for the verified agent endpoint")?;
        Ok(Self { client, expected })
    }

    async fn verify_empty(&self, ctx: &Ctx) -> ProofResult<()> {
        let response = self
            .client
            .list_instances(rpc(ctx), Request::new(pb::ListInstancesRequest::default()))
            .await
            .map_err(|_| "list the agent instances")?;
        require(
            response.msg.instances.is_empty() && response.msg.next_page_token.is_empty(),
            "the disposable owner list must be empty",
        )
    }

    async fn verify_service(&self, ctx: &Ctx) -> ProofResult<()> {
        let response = self
            .client
            .get_capabilities(
                rpc(ctx),
                Request::new(pb::GetCapabilitiesRequest::default()),
            )
            .await
            .map_err(|_| "verify the authenticated agent service")?;
        require(
            response.msg.host_kind == "worker-do"
                && response.msg.models.len() == 1
                && response.msg.models[0].name == MODEL,
            "the registered Worker must expose the dedicated fixture model",
        )?;
        self.verify_empty(ctx).await
    }

    async fn create(&self, ctx: &Ctx, name: &str) -> ProofResult<()> {
        let response = self
            .client
            .create_instance(
                rpc(ctx),
                Request::new(pb::CreateInstanceRequest {
                    name: name.into(),
                    model: MODEL.into(),
                    ..Default::default()
                }),
            )
            .await
            .map_err(|_| "create the owner instance")?;
        require(
            response.msg.name == name && response.msg.model == MODEL,
            "create must return the requested name and model",
        )
    }

    async fn turn(&self, ctx: &Ctx, name: &str, prompt: &str) -> ProofResult<()> {
        use pb::turn_event::Event;

        let request = pb::ChatRequest {
            instance: name.into(),
            prompt: prompt.into(),
            ..Default::default()
        };
        let mut stream = self
            .client
            .chat_stream(rpc(ctx), Request::new(request))
            .await
            .map_err(|_| "start the owner turn stream")?;
        let mut expected = self.expected.as_str();
        let mut complete = false;
        while let Some(message) = stream.receive().await.map_err(|_| "read a turn event")? {
            match message.event {
                Some(Event::Text(text)) if !complete && !text.is_empty() => {
                    expected = expected
                        .strip_prefix(&text)
                        .ok_or("the owner reply differs")?;
                }
                Some(Event::Done(done))
                    if !complete && expected.is_empty() && done.message_count > 0 =>
                {
                    complete = true;
                }
                _ => {
                    return Err(
                        "the fixture turn must contain only expected text and one completion",
                    );
                }
            }
        }
        stream
            .response_trailers()
            .await
            .map_err(|_| "verify the final stream status")?;
        require(complete, "the turn must complete once")
    }

    async fn teardown(&self, ctx: &Ctx, name: &str) -> ProofResult<()> {
        let response = self
            .client
            .list_instances(rpc(ctx), Request::new(pb::ListInstancesRequest::default()))
            .await
            .map_err(|_| "read the owner list before teardown")?;
        if response
            .msg
            .instances
            .iter()
            .any(|instance| instance.name == name)
        {
            self.client
                .destroy_instance(
                    rpc(ctx),
                    Request::new(pb::DestroyInstanceRequest {
                        name: name.into(),
                        ..Default::default()
                    }),
                )
                .await
                .map_err(|_| "destroy the fixture instance")?;
        }
        self.verify_empty(ctx).await
    }
}

fn rpc(ctx: &Ctx) -> RpcCtx {
    RpcCtx::client(ctx.clone()).with_deadline(SandboxLimits::default().rpc_timeout)
}

fn http() -> DynNetClient {
    let limits = SandboxLimits::default();
    HttpClientBuilder::new()
        .expect_continue(false)
        .max_redirects(0)
        .read_timeout(limits.rpc_timeout)
        .build()
}

fn require(condition: bool, failure: &'static str) -> ProofResult<()> {
    condition.then_some(()).ok_or(failure)
}

fn value(owner: &str, field: &str) -> ProofResult<String> {
    std::env::var(format!("CF_PAIRED_AGENT_{owner}_{field}"))
        .ok()
        .filter(|value| !value.is_empty())
        .ok_or("set the owner proof inputs")
}

async fn verify_pair(ctx: &Ctx, first: Owner, second: Owner) -> ProofResult<()> {
    require(
        first.expected != second.expected,
        "the owner replies must differ",
    )?;
    first.verify_service(ctx).await?;
    second.verify_service(ctx).await?;
    let name = format!("paired-{}", SandboxId::generate(ctx).as_str());
    let proof = async {
        first.create(ctx, &name).await?;
        second.verify_empty(ctx).await?;
        second.create(ctx, &name).await?;
        first.turn(ctx, &name, FIRST_PROMPT).await?;
        second.turn(ctx, &name, SECOND_PROMPT).await?;
        first.turn(ctx, &name, REPEAT_PROMPT).await
    }
    .await;
    let (first_cleanup, second_cleanup) =
        futures::join!(first.teardown(ctx, &name), second.teardown(ctx, &name));
    first_cleanup.and(second_cleanup).and(proof)
}

#[test]
#[ignore = "requires two disposable agent-enabled personal Access registrations"]
fn paired_personal_agent_owners_complete_turns() {
    let _pool = foundation_core::valtron::initialize_pool(4, None);
    foundation_core::valtron::block_on_future(async move {
        let ctx = Ctx::host();
        let (first, second) = registration::owners(&ctx).await?;
        Box::pin(verify_pair(&ctx, first, second)).await
    })
    .expect("the paired personal agent proof passes");
}

fn fixture_owner(owner: &str) -> ProofResult<(url::Url, Owner)> {
    let url = url::Url::parse(&value(owner, "URL")?).map_err(|_| "parse the fixture address")?;
    require(
        url.scheme() == "http"
            && url.host_str() == Some("127.0.0.1")
            && url.port().is_some()
            && url.path() == "/"
            && url.username().is_empty()
            && url.password().is_none()
            && url.query().is_none()
            && url.fragment().is_none(),
        "use a loopback fixture origin",
    )?;
    let client = Owner::new(
        url.as_str(),
        "CF-Access-JWT-Assertion",
        value(owner, "ASSERTION")?,
        value(owner, "EXPECTED_TEXT")?,
    )?;
    Ok((url, client))
}

#[test]
#[ignore = "starts through the two-Worker local fixture"]
fn paired_local_agent_owners_complete_turns() {
    let _pool = foundation_core::valtron::initialize_pool(4, None);
    foundation_core::valtron::block_on_future(async move {
        let (first_url, first) = fixture_owner("A")?;
        let (second_url, second) = fixture_owner("B")?;
        require(
            first_url != second_url,
            "use two separate local Worker origins",
        )?;
        Box::pin(verify_pair(&Ctx::host(), first, second)).await
    })
    .expect("the local paired agent proof passes");
}
