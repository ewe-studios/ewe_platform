//! Check the same index through transport negotiation and local native rendering.

use crate::infra::fixtures::media_route;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use foundation_core::valtron::valtron_test;
use foundation_netio::{shared::http::SimpleHeader, PreparedRequestBuilder};
use foundation_ui_native::{infrastructure::testing::ServerStub, NativePlatform};
use foundation_ui_runtime::network::client_hello;
use foundation_ui_wire::{
    read_frame, writer::ClientCaps, Frame, PlacementKind, Platform, PropId, WireLimits,
};
use futures_lite::StreamExt;

// Clients request the same view through different representations.
// Check status, content type, and body for documents, frames, and unsupported media.
#[valtron_test]
async fn one_index_route_negotiates_documents_and_frames() {
    let mut stub =
        ServerStub::start(media_route::context(), None).expect("start the fixture server");
    media_route::register_index(&stub);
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
        let response = client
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
                assert!(text.contains(media_route::PRIMARY_TEXT));
                assert!(text.contains("id=\"application\""));
            }
            Some("application/vnd.ewe.frame") => {
                let frame =
                    read_frame(&bytes, &WireLimits::default()).expect("decode the native frame");
                let messages = frame
                    .kind_as_frame_message()
                    .and_then(|message| message.messages())
                    .expect("read the frame message");
                let renders_text = messages
                    .iter()
                    .filter_map(|message| message.operation()?.ui_as_place()?.operations())
                    .flat_map(|operations| operations.iter())
                    .filter_map(|operation| operation.ui_as_set_text()?.text())
                    .any(|text| text == media_route::PRIMARY_TEXT);
                assert!(renders_text, "the native frame renders the same text");
                assert!(has_live_mount(&frame), "the remote view requests updates");
            }
            _ => assert_eq!(bytes.as_slice(), b""),
        }
    }
    stub.shutdown().await.expect("stop the fixture server");
}

// An embedded view has no remote subscription to open.
// Check both named text elements and the absence of a live mount on every native platform.
#[valtron_test]
async fn embedded_native_frame_contains_both_named_elements_without_a_live_mount() {
    for platform in [
        NativePlatform::Desktop,
        NativePlatform::Ios,
        NativePlatform::Android,
    ] {
        let bytes = media_route::embedded_frame(platform).await;
        let frame = read_frame(&bytes, &WireLimits::default()).expect("decode the shared frame");
        assert!(
            !has_live_mount(&frame),
            "embedded views omit remote channels on {platform:?}"
        );
        assert_eq!(
            frame_text(&frame, media_route::PRIMARY_NAME),
            media_route::PRIMARY_TEXT,
            "{platform:?}"
        );
        assert_eq!(
            frame_text(&frame, media_route::SECONDARY_NAME),
            media_route::SECONDARY_TEXT,
            "{platform:?}"
        );
    }
}

fn has_live_mount(frame: &Frame<'_>) -> bool {
    let messages = frame
        .kind_as_frame_message()
        .and_then(|message| message.messages())
        .expect("the view produces frame operations");
    messages
        .iter()
        .filter_map(|message| message.operation())
        .any(|operation| {
            operation.ui_as_live_mount().is_some()
                || operation
                    .ui_as_place()
                    .and_then(|place| place.operations())
                    .is_some_and(|operations| {
                        operations
                            .iter()
                            .any(|operation| operation.ui_as_live_mount().is_some())
                    })
        })
}

fn frame_text<'a>(frame: &Frame<'a>, name: &str) -> &'a str {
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
