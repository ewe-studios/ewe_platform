//! Check content negotiation on the same registered Hello route.

#[allow(
    dead_code,
    unused_imports,
    reason = "The other Hello hosts use the shared application"
)]
mod app;
#[allow(
    dead_code,
    unused_imports,
    reason = "The other Hello hosts use the shared application"
)]
mod shared;

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use foundation_context::Ctx;
use foundation_core::valtron::valtron_test;
use foundation_netio::{shared::http::SimpleHeader, PreparedRequestBuilder};
use foundation_ui_native::{test_infrastructure::ServerStub, NativePlatform};
use foundation_ui_runtime::{network::client_hello, view::ViewIds};
use foundation_ui_wire::{
    read_frame, writer::ClientCaps, Frame, PlacementKind, Platform, PropId, WireLimits,
};
use futures_lite::StreamExt;

#[valtron_test]
async fn one_hello_route_negotiates_documents_and_frames() {
    let ctx = Ctx::host();
    foundation_core::env::install(&ctx, foundation_core::env::system)
        .expect("install the fixture effects");
    ctx.store(ViewIds::range(1, u32::MAX));
    let mut stub = ServerStub::start(ctx, None).expect("start the fixture server");
    shared::register_index(
        &stub,
        app::application::IndexView::new(
            "alternate media",
            app::application::IndexSource::ServerBacked,
        ),
        false,
    );
    let endpoint = format!("{}/", stub.endpoint());
    let caps = URL_SAFE_NO_PAD.encode(client_hello(&ClientCaps::native_current(Platform::Desktop)));
    let client = foundation_netio::default_http_client();

    for (accept, status, expected_type) in [
        ("text/html", 200, Some("text/html; charset=utf-8")),
        (
            "application/vnd.ewe.frame",
            200,
            Some("application/vnd.ewe.frame"),
        ),
        ("image/png", 406, None),
    ] {
        let mut response = client
            .send_async(
                PreparedRequestBuilder::get(&endpoint)
                    .expect("build the request for the same index")
                    .header(SimpleHeader::ACCEPT, accept)
                    .header(SimpleHeader::custom("x-ewe-hello"), &caps)
                    .build(),
            )
            .await
            .expect("request the actual negotiated response");
        assert_eq!(response.get_status().into_usize(), status);
        assert_eq!(
            response
                .get_headers_ref()
                .get(&SimpleHeader::CONTENT_TYPE)
                .and_then(|values| values.first())
                .map(String::as_str),
            expected_type,
        );
        let mut stream = response.take_async_body();
        let mut bytes = Vec::new();
        while let Some(chunk) = stream.next().await {
            bytes.extend(chunk.expect("read the negotiated body"));
        }
        match expected_type {
            Some("text/html; charset=utf-8") => {
                let text = std::str::from_utf8(&bytes).expect("decode the HTML document");
                assert!(text.starts_with("<!DOCTYPE html><html"));
                assert!(text.contains("alternate media"));
                assert!(text.contains("id=\"application\""));
            }
            Some("application/vnd.ewe.frame") => {
                let frame =
                    read_frame(&bytes, &WireLimits::default()).expect("decode the native frame");
                let messages = frame
                    .kind_as_frame_message()
                    .and_then(|message| message.messages())
                    .expect("read the frame message");
                let greeting = messages
                    .iter()
                    .filter_map(|message| message.operation()?.ui_as_place()?.operations())
                    .flat_map(|operations| operations.iter())
                    .filter_map(|operation| operation.ui_as_set_text()?.text())
                    .any(|text| text == "alternate media");
                assert!(greeting, "the native frame renders the same greeting");
            }
            _ => assert!(bytes.is_empty()),
        }
    }
    stub.shutdown().await.expect("stop the fixture server");
}

#[valtron_test]
async fn embedded_native_frame_contains_both_greetings_without_a_live_mount() {
    for platform in [
        NativePlatform::Desktop,
        NativePlatform::Ios,
        NativePlatform::Android,
    ] {
        let bytes = shared::embedded_frame(platform).await;
        let frame = read_frame(&bytes, &WireLimits::default()).expect("decode the shared frame");
        let messages = frame
            .kind_as_frame_message()
            .and_then(|message| message.messages())
            .expect("the embedded shared view produces frame operations");
        assert!(
            messages
                .iter()
                .filter_map(|message| message.operation()?.ui_as_live_mount())
                .next()
                .is_none(),
            "embedded views do not mount remote channels on {platform:?}"
        );
        assert_eq!(frame_greeting_text(&frame, "local-hello"), "hello");
        assert_eq!(frame_greeting_text(&frame, "shared-hello"), "hello");
    }
}

fn frame_greeting_text<'a>(frame: &Frame<'a>, name: &str) -> &'a str {
    let placements = frame
        .kind_as_frame_message()
        .and_then(|message| message.messages())
        .expect("the shared view produces a frame message");
    let operations = || {
        placements
            .iter()
            .filter_map(|message| message.operation()?.ui_as_place())
            .filter(|place| place.kind() == PlacementKind::FullView)
            .filter_map(|place| place.operations())
            .flat_map(|operations| operations.iter())
    };
    let mut matches = operations().filter_map(|operation| {
        let id = operation.ui_as_set_prop()?;
        (id.prop() == PropId::ID && id.value_as_text()?.v()? == name).then_some(id.node_id())
    });
    let node = matches
        .next()
        .expect("the shared view has the named element");
    assert!(
        matches.next().is_none(),
        "the shared view has one element named {name}"
    );
    operations()
        .filter_map(|operation| operation.ui_as_set_text())
        .find(|text| text.node_id() == node)
        .and_then(|text| text.text())
        .expect("the named element has text")
}
