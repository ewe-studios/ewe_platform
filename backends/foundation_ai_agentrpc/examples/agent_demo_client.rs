//! An agent service client for the two-guest sandbox example.

use std::sync::Arc;
use std::time::Duration;

use foundation_ai_agentrpc::proto::v1::__buffa::oneof::turn_event::Event;
use foundation_ai_agentrpc::proto::v1::agent_service::AgentServiceClient;
use foundation_ai_agentrpc::proto::v1::{
    ChatRequest, CreateInstanceRequest, GetCapabilitiesRequest,
};
use foundation_connectrpc::{ClientOptions, H1Transport, Request, RpcCtx};
use foundation_context::Ctx;
use foundation_core::valtron::{block_on_future, valtron};
use foundation_netio::http::NativeHttpClient;

#[valtron]
fn main() {
    if let Err(error) = block_on_future(run()) {
        eprintln!("agent demo client: {error}");
        std::process::exit(1);
    }
}

async fn run() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let host = Ctx::try_host()?;
    foundation_core::env::install(&host, foundation_core::env::system)?;
    let client = AgentServiceClient::new(
        Arc::new(H1Transport::new(Arc::new(NativeHttpClient::from_system()))),
        "http://127.0.0.1:7443",
        ClientOptions::new().with_connect(),
    )?;
    let rpc = || RpcCtx::background().with_deadline(Duration::from_secs(10));
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [command] if command == "ready" => {
            client
                .get_capabilities(rpc(), Request::new(GetCapabilitiesRequest::default()))
                .await?;
        }
        [command, name, expected] if command == "create" || command == "turn" => {
            if command == "create" {
                let created = client
                    .create_instance(
                        rpc(),
                        Request::new(CreateInstanceRequest {
                            name: name.clone(),
                            model: "assistant".into(),
                            ..Default::default()
                        }),
                    )
                    .await?;
                if created.msg.name != *name || created.msg.model != "assistant" {
                    return Err("The service returned a different instance or model".into());
                }
                println!("Created instance {name}");
            }
            let mut reply = client
                .chat_stream(
                    rpc(),
                    Request::new(ChatRequest {
                        instance: name.clone(),
                        prompt: "Return the demo reply.".into(),
                        ..Default::default()
                    }),
                )
                .await?;
            let mut events = 0;
            let mut remaining = expected.as_str();
            let mut done = false;
            while let Some(item) = reply.receive().await? {
                match item.event {
                    Some(Event::Text(text)) if !text.is_empty() && !done => {
                        remaining = remaining
                            .strip_prefix(&text)
                            .ok_or("The text event did not match the expected reply")?;
                        events += 1;
                        println!("{name} text event {events}: {text}");
                    }
                    Some(Event::Done(summary)) if !done && summary.message_count > 0 => {
                        done = true;
                    }
                    Some(Event::Text(_) | Event::Done(_)) => {
                        return Err("Invalid event order or contents".into());
                    }
                    Some(Event::Failed(failed)) => return Err(failed.message.into()),
                    _ => {}
                }
            }
            if !done || events < 2 || !remaining.is_empty() {
                return Err("Expected at least two text events and a final result".into());
            }
            println!("{name} completed");
        }
        _ => return Err("Use ready, create INSTANCE REPLY, or turn INSTANCE REPLY".into()),
    }
    Ok(())
}
