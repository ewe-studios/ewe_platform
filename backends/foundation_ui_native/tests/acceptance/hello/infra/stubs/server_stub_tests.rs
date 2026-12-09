//! Test the remote fixture's control requests apart from the Hello scenarios.

#[allow(
    dead_code,
    reason = "The Hello scenarios use the other fixture operations"
)]
#[path = "server_stub.rs"]
mod server_stub;

use foundation_context::Ctx;
use foundation_core::valtron::{valtron_test, Stream};
use foundation_netio::{
    default_http_client,
    event_source::Event,
    shared::{
        client::{BoxedSseFutureStream, SseProgress},
        http::{SimpleHeader, SimpleMethod, SimpleUrl, Status},
    },
    PreparedRequestBuilder,
};
use foundation_ui_wire::{ops, MessageT};
use futures_lite::StreamExt;
use server_stub::{PreparedResponse, Stub};
use std::time::Duration;

#[valtron_test]
async fn prepares_new_http_responses_while_a_subscription_is_open() {
    const LIVE: &str = "/live";
    let timeout = Duration::from_secs(10);
    let ctx = Ctx::host();
    let stub = Stub::start(ctx.clone(), Some((1, LIVE)));
    let address = format!("{}{LIVE}?stream_id=1&resume_from=0", stub.endpoint());
    let mut subscription = default_http_client()
        .send_sse_async(
            PreparedRequestBuilder::get(&address)
                .expect("build the subscription request")
                .header(SimpleHeader::ACCEPT, "text/event-stream")
                .build(),
        )
        .await
        .expect("open the live fixture stream");
    stub.wait_for_subscription(timeout).await;

    let path = "/app/probe+ready";
    let method = SimpleMethod::Custom("REPORT2".into());
    let client = foundation_netio::default_http_client();
    let url = format!("{}{path}", stub.endpoint());
    let status = client
        .send_async(PreparedRequestBuilder::get(&url).unwrap().build())
        .await
        .expect("request the unprepared route")
        .get_status()
        .into_usize();
    assert_eq!(status, 404);

    reject_invalid_preparations(&stub).await;

    let mut prepared = PreparedResponse::asset(
        "",
        "text/plain",
        b"prepared while the subscription stays open".to_vec(),
    );
    prepared.method = method.clone();
    prepared.path = SimpleUrl::url_only(path);
    prepared.status = Status::Numbered(598, String::new());
    prepared.headers.insert(
        SimpleHeader::SET_COOKIE,
        vec![
            "a=one; Expires=Wed, 21 Oct 2015 07:28:00 GMT".into(),
            "b=two".into(),
        ],
    );
    assert_eq!(stub.prepare(prepared).await.into_usize(), 204);

    let wrong_method = client
        .send_async(
            PreparedRequestBuilder::post(&url)
                .unwrap()
                .body_text("")
                .build(),
        )
        .await
        .expect("request the prepared path with another method");
    assert_eq!(wrong_method.get_status().into_usize(), 405);
    let response = client
        .send_async(PreparedRequestBuilder::new(method, &url).unwrap().build())
        .await
        .expect("request the prepared response");
    assert_eq!(response.get_status().into_usize(), 598);
    assert_eq!(
        response
            .get_headers_ref()
            .get(&SimpleHeader::SET_COOKIE)
            .map(Vec::as_slice),
        Some(
            [
                "a=one; Expires=Wed, 21 Oct 2015 07:28:00 GMT".into(),
                "b=two".into()
            ]
            .as_slice()
        ),
    );
    assert_eq!(
        response
            .get_headers_ref()
            .get(&SimpleHeader::CONTENT_TYPE)
            .and_then(|values| values.first())
            .map(String::as_str),
        Some("text/plain")
    );
    let mut stream = response.take_async_body();
    let mut bytes = Vec::new();
    while let Some(chunk) = stream.next().await {
        bytes.extend(chunk.expect("read the prepared probe body"));
    }
    assert_eq!(bytes, b"prepared while the subscription stays open");
    let mut message = MessageT::default();
    message.operation = Some(Box::new(ops::set_text(1, "stream still open")));
    assert_eq!(
        stub.publisher()
            .push_messages(vec![message])
            .expect("publish one stream update"),
        1
    );
    let data =
        foundation_context::timer::with_timeout(next_event_data(&mut subscription), timeout, &ctx)
            .await
            .expect("receive the update on the original connection");
    assert!(!data.is_empty());
}

async fn reject_invalid_preparations(stub: &Stub) {
    for rejected in [
        "/__fixture/prepare?replace=1",
        "/__fixture//prepare?replace=1",
        "/app/:route::invalid",
        "/outside",
        "/app/",
    ] {
        let mut prepared = PreparedResponse::asset("", "text/plain", b"rejected".to_vec());
        prepared.method = SimpleMethod::POST;
        prepared.path = SimpleUrl::url_only(rejected);
        assert_eq!(stub.prepare(prepared).await.into_usize(), 400);
    }

    let mut interim = PreparedResponse::asset("__fixture/interim", "text/plain", Vec::new());
    interim.status = Status::Continue;
    assert_eq!(stub.prepare(interim).await.into_usize(), 400);

    let mut framed = PreparedResponse::asset("__fixture/framed", "text/plain", Vec::new());
    framed
        .headers
        .insert(SimpleHeader::CONTENT_LENGTH, vec!["0".into()]);
    assert_eq!(stub.prepare(framed).await.into_usize(), 400);

    let mut invalid = PreparedResponse::asset("__fixture/invalid", "text/plain", Vec::new());
    invalid.headers.insert(
        SimpleHeader::custom("x-invalid"),
        vec!["invalid\r\nvalue".into()],
    );
    assert_eq!(stub.prepare(invalid).await.into_usize(), 400);
}

async fn next_event_data(subscription: &mut BoxedSseFutureStream) -> String {
    while let Some(item) = subscription.next().await {
        match item {
            Stream::Next(parsed) => {
                if let Event::Message { data, .. } = parsed.event {
                    return data;
                }
            }
            Stream::Pending(SseProgress::Failed(error)) => {
                panic!("the live fixture stream failed: {error}");
            }
            _ => {}
        }
    }
    panic!("the live fixture stream closed before the update")
}
