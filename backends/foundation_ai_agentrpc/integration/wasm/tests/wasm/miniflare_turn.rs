use foundation_ai_agentrpc::core::model::ModelRequest;
use foundation_ai_agentrpc::core::registry::InstanceSpec;
use js_sys::{Function, Reflect};
use wasm_bindgen::{JsCast, JsValue};

use super::{
    Duration, SecretDomain, SecretIssuer, SecretRequest, SigningKey, WebClient, ctx, encode, pb,
    signed_capabilities, wasm_bindgen_test,
};

#[wasm_bindgen_test]
async fn browser_streams_a_turn_from_miniflare() {
    let global = js_sys::global();
    let endpoint = Reflect::get(&global, &JsValue::from_str("__EWE_AGENT_RPC_FIXTURE_URL"))
        .expect("fixture URL")
        .as_string()
        .expect("run the Miniflare browser fixture");
    let release = Reflect::get(&global, &JsValue::from_str("__EWE_AGENT_RPC_FIRST_TEXT"))
        .expect("fixture callback")
        .dyn_into::<Function>()
        .expect("fixture callback function");
    let issuer = SecretIssuer::new(
        SecretDomain::AGENT_RPC,
        SigningKey::from_seed([7; 32], Some("browser-fixture".into())),
        ctx(),
        Duration::from_secs(60),
    );
    let secret = issuer
        .issue(&SecretRequest::access(
            Duration::from_secs(60),
            "https://agents.fixture.invalid",
        ))
        .expect("issue the test credential");
    let client = WebClient::from_access_payload(&encode(&pb::BootstrapPayload {
        url: endpoint,
        token: secret.encode().to_string(),
        capabilities: Some(signed_capabilities(&["signed-secret"])).into(),
        ..Default::default()
    }))
    .expect("build the browser client");
    let name = "browser-turn";
    client
        .create_instance(InstanceSpec {
            name: name.into(),
            model: ModelRequest {
                name: Some("fixture".into()),
                kind: None,
                device: None,
            },
            ..Default::default()
        })
        .await
        .expect("create the browser instance");

    use pb::__buffa::oneof::turn_event::Event;
    let mut events = client.chat_stream(name, "Stream the fixture reply");
    let mut text = String::new();
    let mut completed = 0;
    while let Some(item) = std::future::poll_fn(|cx| events.as_mut().poll_next(cx)).await {
        match item.expect("receive a successful stream item").event {
            Some(Event::Text(part)) => {
                assert_eq!(completed, 0, "text precedes completion");
                if text.is_empty() {
                    assert_eq!(part, "first part");
                    release
                        .call0(&global)
                        .expect("release the final fixture event");
                }
                text.push_str(&part);
            }
            Some(Event::Done(_)) => completed += 1,
            Some(Event::Failed(failed)) => panic!("turn failed: {}", failed.message),
            _ => {}
        }
    }
    client
        .destroy_instance(name)
        .await
        .expect("destroy browser instance");
    assert_eq!(text, "first part second part");
    assert_eq!(completed, 1);
}
