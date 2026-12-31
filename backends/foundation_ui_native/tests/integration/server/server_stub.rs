//! Test the remote fixture's control requests apart from the Hello scenarios.

mod recovery;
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
use foundation_ui_native::infrastructure::testing::{
    Exchange, PreparedResponse, Selection, ServerStub,
};
use foundation_ui_wire::{ops, MessageT};
use futures_lite::StreamExt;
use std::time::Duration;

#[valtron_test(threads = 8)]
async fn prepares_new_http_responses_while_a_subscription_is_open() {
    const LIVE: &str = "/live";
    let timeout = Duration::from_secs(10);
    let ctx = Ctx::host();
    foundation_core::env::install(&ctx, foundation_core::env::system)
        .expect("install the fixture effects");
    let mut stub =
        ServerStub::start(ctx.clone(), Some((1, LIVE))).expect("start the fixture server");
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
    stub.wait_for_subscription(timeout)
        .await
        .expect("observe the open subscription");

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
    assert_eq!(
        stub.prepare(prepared)
            .await
            .expect("prepare the response")
            .into_usize(),
        204
    );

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
        stub.publish(vec![message.clone()])
            .expect("publish one stream update"),
        1
    );
    let data =
        foundation_context::timer::with_timeout(next_event_data(&mut subscription), timeout, &ctx)
            .await
            .expect("receive the update on the original connection");
    assert_ne!(data, "");
    let publications = stub.publications();
    assert_eq!(publications.len(), 1);
    assert_eq!(publications[0].sequence, 1);
    assert_eq!(publications[0].messages, [message]);
    let exchanges = stub.exchanges();
    assert_eq!(exchanges[0].request.request_url.path(), LIVE);
    assert!(matches!(exchanges[0].selection(), Selection::Subscription));
    let statuses: Vec<_> = exchanges
        .iter()
        .filter_map(|entry| {
            let Selection::Response(response) = entry.selection() else {
                return None;
            };
            Some((entry.control, response.get_status().into_usize()))
        })
        .collect();
    assert_eq!(
        statuses,
        [
            (false, 404),
            (true, 400),
            (true, 400),
            (true, 400),
            (true, 400),
            (true, 400),
            (true, 400),
            (true, 400),
            (true, 400),
            (true, 204),
            (false, 405),
            (false, 598),
        ]
    );
    let response = exchanges
        .iter()
        .filter_map(|entry| match entry.selection() {
            Selection::Response(response) => Some(response),
            _ => None,
        })
        .find(|response| response.get_status().into_usize() == 598)
        .unwrap();
    assert_eq!(response.get_body_ref().as_ref(), bytes);
    assert_eq!(
        response.get_headers_ref()[&SimpleHeader::SET_COOKIE].len(),
        2
    );

    stub.shutdown().await.expect("stop the fixture server");
    foundation_context::timer::with_timeout(
        async {
            while let Some(item) = subscription.next().await {
                if matches!(
                    item,
                    Stream::Pending(SseProgress::Reconnecting | SseProgress::Failed(_))
                ) {
                    return;
                }
            }
        },
        timeout,
        &ctx,
    )
    .await
    .expect("close the active subscription during fixture shutdown");
    drop(subscription);
    assert!(stub.exchanges().is_empty());
    assert!(stub.publications().is_empty());
}

async fn reject_invalid_preparations(stub: &ServerStub) {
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
        assert_eq!(
            stub.prepare(prepared)
                .await
                .expect("prepare the response")
                .into_usize(),
            400
        );
    }

    let mut interim = PreparedResponse::asset("__fixture/interim", "text/plain", Vec::new());
    interim.status = Status::Continue;
    assert_eq!(
        stub.prepare(interim)
            .await
            .expect("prepare the response")
            .into_usize(),
        400
    );

    let mut framed = PreparedResponse::asset("__fixture/framed", "text/plain", Vec::new());
    framed
        .headers
        .insert(SimpleHeader::CONTENT_LENGTH, vec!["0".into()]);
    assert_eq!(
        stub.prepare(framed)
            .await
            .expect("prepare the response")
            .into_usize(),
        400
    );

    let mut invalid = PreparedResponse::asset("__fixture/invalid", "text/plain", Vec::new());
    invalid.headers.insert(
        SimpleHeader::custom("x-invalid"),
        vec!["invalid\r\nvalue".into()],
    );
    assert_eq!(
        stub.prepare(invalid)
            .await
            .expect("prepare the response")
            .into_usize(),
        400
    );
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

#[valtron_test(threads = 8)]
async fn retains_the_selected_response_for_each_overlapping_request() {
    use foundation_netio::shared::http::{SimpleHeaders, SimpleResponse};
    use std::sync::Arc;

    let ctx = Ctx::host();
    foundation_core::env::install(&ctx, foundation_core::env::system)
        .expect("install the fixture effects");
    let mut stub = ServerStub::start(ctx.clone(), None).expect("start the fixture server");
    for (path, status, body, hold) in [
        ("/slow", Status::Created, &b"first"[..], true),
        ("/fast", Status::Accepted, &b"second"[..], false),
    ] {
        stub.register_response(
            SimpleMethod::GET,
            path,
            SimpleResponse::new(status, SimpleHeaders::new(), Arc::from(body)),
            hold,
        )
        .expect("register the fixture route");
    }

    let (first, second) = futures_lite::future::zip(request_body(&stub, "/slow"), async {
        foundation_context::timer::with_timeout(
            async {
                while !stub
                    .exchanges()
                    .first()
                    .is_some_and(|entry| matches!(entry.selection(), Selection::Pending))
                {
                    foundation_context::timer::sleep_for(Duration::from_millis(10), &ctx).await;
                }
            },
            Duration::from_secs(10),
            &ctx,
        )
        .await
        .expect("wait for the held request");
        let second = request_body(&stub, "/fast").await;
        let exchanges = stub.drain_selected();
        assert_eq!(exchanges.len(), 1);
        assert_response(&exchanges[0], "/fast", 202, b"second");
        let pending = stub.exchanges();
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].request.request_url.path(), "/slow");
        assert!(matches!(pending[0].selection(), Selection::Pending));
        stub.release_initial_response()
            .expect("release the held response");
        second
    })
    .await;
    assert_eq!(first, (201, b"first".to_vec()));
    assert_eq!(second, (202, b"second".to_vec()));
    let selected = stub.drain_selected();
    assert_eq!(selected.len(), 1);
    assert_response(&selected[0], "/slow", 201, b"first");
    assert!(stub.exchanges().is_empty());
    stub.register_view(
        SimpleMethod::GET,
        "/view",
        |_, request| async move {
            assert_eq!(request.request_url.path(), "/view");
            Ok::<_, std::io::Error>(SimpleResponse::new(
                Status::OK,
                SimpleHeaders::from([(SimpleHeader::CONTENT_TYPE, vec!["text/plain".into()])]),
                Arc::from(&b"view payload"[..]),
            ))
        },
        false,
    )
    .expect("register the fixture route");
    assert_eq!(
        request_body(&stub, "/view").await,
        (200, b"view payload".to_vec())
    );
    let entries = stub.drain_selected();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].request.request_url.path(), "/view");
    let Selection::Response(response) = entries[0].selection() else {
        panic!("the live view selects a typed reply");
    };
    assert_eq!(
        response.get_headers_ref()[&SimpleHeader::CONTENT_TYPE],
        ["text/plain"]
    );
    stub.shutdown().await.expect("stop the fixture server");

    let mut next = ServerStub::start(ctx, None).expect("start the next fixture");
    assert!(next.exchanges().is_empty());
    assert!(next.publications().is_empty());
    assert_eq!(
        request_body(&next, "/slow").await,
        (404, b"Not Found".to_vec())
    );
    next.shutdown().await.expect("stop the fixture server");
    assert!(next.exchanges().is_empty());
}

#[valtron_test(threads = 8)]
async fn held_view_sends_headers_before_releasing_the_body() {
    use foundation_netio::shared::http::{SimpleHeaders, SimpleResponse};
    use std::sync::Arc;

    let ctx = Ctx::host();
    foundation_core::env::install(&ctx, foundation_core::env::system)
        .expect("install the fixture effects");
    let mut stub = ServerStub::start(ctx.clone(), None).expect("start the fixture server");
    stub.register_view(
        SimpleMethod::GET,
        "/",
        |_, _| async {
            Ok::<_, std::io::Error>(SimpleResponse::new(
                Status::OK,
                SimpleHeaders::from([(SimpleHeader::CONTENT_TYPE, vec!["text/plain".into()])]),
                Arc::from(&b"view payload"[..]),
            ))
        },
        true,
    )
    .expect("register the held view");

    let request = PreparedRequestBuilder::get(&format!("{}/", stub.endpoint()))
        .expect("build the held view request")
        .build();
    let client = default_http_client();
    let response = foundation_context::timer::with_timeout(
        client.send_async(request),
        Duration::from_secs(3),
        &ctx,
    )
    .await
    .expect("receive the headers before releasing the view")
    .expect("read the selected response");
    assert_eq!(response.get_status(), Status::OK);
    assert_eq!(
        response.get_headers_ref().get(&SimpleHeader::CONTENT_TYPE),
        Some(&vec!["text/plain".to_owned()]),
    );
    assert!(matches!(
        stub.exchanges()[0].selection(),
        Selection::Pending
    ));

    let mut body = response.take_async_body();
    assert!(futures_lite::future::poll_once(body.next()).await.is_none());
    stub.release_initial_response()
        .expect("release the held view");
    let mut received = Vec::new();
    while let Some(chunk) = body.next().await {
        received.extend(chunk.expect("read the view body"));
    }
    assert_eq!(received, b"view payload");
    assert_response(&stub.exchanges()[0], "/", 200, b"view payload");
    stub.shutdown().await.expect("stop the fixture server");
}

#[valtron_test(threads = 8)]
async fn interrupted_response_sends_the_requested_prefix_before_the_error() {
    use foundation_netio::{
        http::NativeHttpClient,
        shared::{
            client::{HttpClient, SystemDnsResolver},
            http::{SimpleHeaders, SimpleResponse},
        },
    };
    use foundation_ui_native::infrastructure::testing::StubError;
    use std::sync::Arc;

    const PATH: &str = "/interrupted";
    const BODY: &[u8] = b"complete fixture body";
    const PREFIX: &[u8] = b"comple";
    let mut stub =
        ServerStub::start(foundation_core::env::host(), None).expect("start the fixture server");
    let response = |status| SimpleResponse::new(status, SimpleHeaders::new(), Arc::from(BODY));
    for length in [0, BODY.len(), BODY.len() + 1] {
        assert!(matches!(
            stub.register_interrupted_response(
                SimpleMethod::GET,
                PATH,
                response(Status::OK),
                length
            ),
            Err(StubError::InvalidResponse(_))
        ));
    }
    for (method, status) in [
        (SimpleMethod::HEAD, Status::OK),
        (SimpleMethod::CONNECT, Status::OK),
        (SimpleMethod::GET, Status::Continue),
        (SimpleMethod::GET, Status::NoContent),
        (SimpleMethod::GET, Status::ResetContent),
        (SimpleMethod::GET, Status::NotModified),
    ] {
        assert!(matches!(
            stub.register_interrupted_response(method, PATH, response(status), PREFIX.len()),
            Err(StubError::InvalidResponse(_))
        ));
    }
    stub.register_interrupted_response(SimpleMethod::GET, PATH, response(Status::OK), PREFIX.len())
        .expect("register a response with an interrupted body");

    let request = PreparedRequestBuilder::get(&format!("{}{PATH}", stub.endpoint()))
        .expect("build the fixture request")
        .build();
    let (status, headers, mut body) = NativeHttpClient::new(SystemDnsResolver)
        .full_body_threshold(0)
        .send_async(request)
        .await
        .expect("read the fixture response head")
        .into_async_parts();
    assert_eq!(status, Status::OK);
    assert_eq!(
        headers[&SimpleHeader::CONTENT_LENGTH],
        [BODY.len().to_string()]
    );

    let mut received = Vec::new();
    let error = loop {
        match body.next().await {
            Some(Ok(bytes)) => received.extend(bytes),
            Some(Err(error)) => break error,
            None => panic!("the fixture reported a complete body after the interruption"),
        }
    };
    assert_eq!(received, PREFIX);
    assert_eq!(
        error.to_string(),
        format!(
            "body truncated: expected {} bytes per Content-Length, got {}",
            BODY.len(),
            PREFIX.len()
        )
    );
    assert_response(&stub.exchanges()[0], PATH, 200, PREFIX);
    stub.shutdown().await.expect("stop the fixture server");
}

async fn request_body(stub: &ServerStub, path: &str) -> (usize, Vec<u8>) {
    let url = format!("{}{path}", stub.endpoint());
    let response = default_http_client()
        .send_async(
            PreparedRequestBuilder::get(&url)
                .expect("build a fixture request")
                .build(),
        )
        .await
        .expect("send the fixture request");
    let status = response.get_status().into_usize();
    let mut body = response.take_async_body();
    let mut bytes = Vec::new();
    while let Some(chunk) = body.next().await {
        bytes.extend(chunk.expect("read the fixture response"));
    }
    (status, bytes)
}

fn assert_response(entry: &Exchange, path: &str, status: usize, body: &[u8]) {
    assert_eq!(entry.request.request_url.path(), path);
    let Selection::Response(response) = entry.selection() else {
        panic!("the request must have a selected HTTP response");
    };
    assert_eq!(response.get_status().into_usize(), status);
    assert_eq!(response.get_body_ref().as_ref(), body);
}

#[cfg(feature = "desktop")]
#[valtron_test(threads = 8)]
async fn desktop_action_transport_rejects_invalid_and_multiple_reply_frames() {
    use foundation_ui_native::{desktop::HttpActionTransport, HostTransport};
    use foundation_ui_runtime::network::client_hello;
    use foundation_ui_wire::{writer::ClientCaps, Platform, WireLimits};

    let ctx = Ctx::host();
    foundation_core::env::install(&ctx, foundation_core::env::system).unwrap();
    let mut stub = ServerStub::start(ctx, None).unwrap();
    let hello = client_hello(&ClientCaps::native_current(Platform::Desktop));
    let framed = [
        u32::try_from(hello.len()).unwrap().to_le_bytes().as_slice(),
        &hello,
    ]
    .concat();
    let transport = HttpActionTransport::new(
        format!("{}/app/exchange", stub.endpoint()),
        default_http_client(),
        WireLimits::default(),
    );
    assert!(transport.send(vec![0]).await.is_err());
    assert!(transport.send(hello.clone()).await.is_err());
    for (reply, valid) in [
        (Vec::new(), false),
        (framed.clone(), true),
        ([framed.clone(), framed].concat(), false),
    ] {
        let mut prepared = PreparedResponse::asset("exchange", "application/primal-frame", reply);
        prepared.method = SimpleMethod::POST;
        prepared.path = SimpleUrl::url_only("/app/exchange");
        stub.prepare(prepared).await.unwrap();
        let result = transport.send(hello.clone()).await;
        if valid {
            assert_eq!(result.unwrap(), Some(hello.clone()));
        } else {
            assert!(result.is_err());
        }
    }
    stub.shutdown().await.unwrap();
}
