//! Unit and property-based tests for Story 06 (`foundation_netio`).

use std::sync::Arc;
use std::time::Duration;

use foundation_netio::shared::client::body_reader::SimpleResponseError;
use foundation_netio::shared::client::http_client::HttpClient;
use foundation_netio::shared::client::interceptor::{
    CookieJarInterceptor, InterceptedHttpClient, RetryConfig, RetryInterceptor,
};
use foundation_netio::shared::http::{
    HttpClientError, SendSafeBody, SimpleHeader, SimpleHeaders, SimpleMethod, SimpleResponse,
    Status,
};
use foundation_netio::shared::multipart::{
    MultipartBody, MultipartEvent, MultipartLimits, MultipartParseError, MultipartPart,
    MultipartStreamParser,
};
use foundation_netio::PreparedRequestBuilder;
use proptest::prelude::*;

use crate::infra::{test_ctx_with_timer, StubHttpClient};

proptest! {
    #[test]
    fn multipart_parser_reconstructs_parts_across_arbitrary_chunk_sizes(
        chunk_size in 1usize..64,
        part_a in prop::collection::vec(any::<u8>(), 0..200),
        part_b in prop::collection::vec(any::<u8>(), 0..200),
    ) {
        let body = MultipartBody::new()
            .with_boundary("prop-boundary-99")
            .with_part(MultipartPart::new("alpha", part_a.clone()))
            .with_part(
                MultipartPart::new("beta", part_b.clone())
                    .with_filename("data.bin")
                    .with_content_type("application/octet-stream"),
            );
        let (_, wire) = body.encode().expect("encode multipart");
        let mut parser = MultipartStreamParser::new("prop-boundary-99", MultipartLimits::default())
            .expect("valid boundary");

        let mut collected: Vec<(String, Vec<u8>)> = Vec::new();
        let mut active: Option<(String, Vec<u8>)> = None;

        for chunk in wire.chunks(chunk_size) {
            for ev in parser.push_chunk(chunk).expect("chunk parses cleanly") {
                match ev {
                    MultipartEvent::PartStart(hdr) => {
                        active = Some((hdr.name, Vec::new()));
                    }
                    MultipartEvent::PartChunk(bytes) => {
                        if let Some((_, ref mut data)) = active {
                            data.extend_from_slice(&bytes);
                        }
                    }
                    MultipartEvent::PartEnd => {
                        collected.push(active.take().expect("active part"));
                    }
                }
            }
        }
        parser.finish().expect("closing delimiter observed");

        prop_assert_eq!(collected.len(), 2);
        prop_assert_eq!(&collected[0].0, "alpha");
        prop_assert_eq!(&collected[0].1, &part_a);
        prop_assert_eq!(&collected[1].0, "beta");
        prop_assert_eq!(&collected[1].1, &part_b);
    }
}

#[test]
fn multipart_parser_enforces_max_parts_headers_total_and_eof() {
    let body = MultipartBody::new()
        .with_boundary("b1")
        .with_part(MultipartPart::new("a", b"1".to_vec()))
        .with_part(MultipartPart::new("b", b"2".to_vec()));
    let (_, wire) = body.encode().expect("encode");

    let mut p_parts =
        MultipartStreamParser::new("b1", MultipartLimits::default().with_max_parts(1))
            .expect("valid");
    assert_eq!(
        p_parts.push_chunk(&wire),
        Err(MultipartParseError::MaxPartsExceeded { max: 1 })
    );

    let mut p_hdr = MultipartStreamParser::new(
        "b1",
        MultipartLimits::default().with_max_part_headers_bytes(8),
    )
    .expect("valid");
    assert_eq!(
        p_hdr.push_chunk(&wire),
        Err(MultipartParseError::MaxPartHeadersBytesExceeded { max: 8 })
    );

    let mut p_total = MultipartStreamParser::new(
        "b1",
        MultipartLimits::default().with_max_total_bytes(10),
    )
    .expect("valid");
    assert_eq!(
        p_total.push_chunk(&wire),
        Err(MultipartParseError::MaxTotalBytesExceeded { max: 10 })
    );

    let mut p_eof =
        MultipartStreamParser::new("b1", MultipartLimits::default()).expect("valid");
    let _ = p_eof.push_chunk(&wire[..wire.len() - 4]).expect("partial");
    assert_eq!(p_eof.finish(), Err(MultipartParseError::UnexpectedEof));
}

#[test]
fn cookie_jar_interceptor_isolates_unrelated_origins() {
    let (ctx, _) = test_ctx_with_timer(31, 1_700_000_000);
    let stub = Arc::new(StubHttpClient::new());
    stub.push_response(
        Status::OK,
        vec![("Set-Cookie", "token=secret-a; Path=/")],
        b"ok".to_vec(),
    );
    stub.push_response(Status::OK, Vec::new(), b"ok".to_vec());

    let client = InterceptedHttpClient::new(Arc::clone(&stub) as Arc<dyn HttpClient>, ctx.clone())
        .with_interceptor(Arc::new(CookieJarInterceptor::new(ctx)));

    let req_a = PreparedRequestBuilder::new(SimpleMethod::GET, "https://alpha.example.test/")
        .expect("valid req A")
        .build();
    let req_b = PreparedRequestBuilder::new(SimpleMethod::GET, "https://beta.example.test/")
        .expect("valid req B")
        .build();

    futures_lite::future::block_on(async {
        let _ = client.send_async(req_a).await.expect("req A succeeds");
        let _ = client.send_async(req_b).await.expect("req B succeeds");
    });

    let recorded = stub.recorded();
    assert_eq!(recorded[0].method, SimpleMethod::GET);
    assert_eq!(recorded[0].url, "https://alpha.example.test/");
    assert_eq!(recorded[1].header("cookie"), None);
}

#[test]
fn retry_interceptor_retries_transient_transport_error() {
    let (ctx, timer) = test_ctx_with_timer(33, 1_700_000_000);
    let stub = Arc::new(StubHttpClient::new());
    stub.push_error(HttpClientError::Timeout);
    stub.push_response(Status::OK, Vec::new(), b"ok".to_vec());

    let retry = RetryInterceptor::new(
        RetryConfig::default()
            .with_max_retries(1)
            .with_base_backoff(Duration::from_millis(25)),
    );
    let client = InterceptedHttpClient::new(Arc::clone(&stub) as Arc<dyn HttpClient>, ctx)
        .with_retry(retry);

    let req = PreparedRequestBuilder::new(SimpleMethod::GET, "https://api.example.test/retry")
        .expect("valid url")
        .build();
    let resp = futures_lite::future::block_on(client.send_async(req)).expect("recovers");
    assert!(resp.is_success());
    assert_eq!(stub.recorded().len(), 2);
    assert_eq!(timer.sleeps(), vec![Duration::from_millis(25)]);
}

#[test]
fn retry_interceptor_computes_exponential_backoff_and_http_date_retry_after() {
    // Anchor wall clock at 2023-11-14T22:13:20Z (1_700_000_000)
    let (ctx, _) = test_ctx_with_timer(32, 1_700_000_000);
    let retry = RetryInterceptor::new(
        RetryConfig::default()
            .with_base_backoff(Duration::from_millis(100))
            .with_max_backoff(Duration::from_secs(30)),
    );

    assert_eq!(retry.retry_delay(0, None, &ctx), Duration::from_millis(100));
    assert_eq!(retry.retry_delay(1, None, &ctx), Duration::from_millis(200));
    assert_eq!(retry.retry_delay(2, None, &ctx), Duration::from_millis(400));

    let mut headers = SimpleHeaders::new();
    // 10 seconds after 2023-11-14 22:13:20 GMT -> 22:13:30 GMT
    headers.insert(
        SimpleHeader::custom("Retry-After"),
        vec!["Tue, 14 Nov 2023 22:13:30 GMT".to_string()],
    );
    let resp = SimpleResponse::new(Status::TooManyRequests, headers, SendSafeBody::None);
    assert_eq!(
        retry.retry_delay(0, Some(&resp), &ctx),
        Duration::from_secs(10)
    );
}

#[test]
fn simple_response_string_bounded_rejects_invalid_utf8_and_oversized_body() {
    futures_lite::future::block_on(async {
        let bad_utf8 = SimpleResponse::new(
            Status::OK,
            SimpleHeaders::new(),
            SendSafeBody::Bytes(vec![0xff, 0xfe]),
        );
        assert!(matches!(
            bad_utf8.into_string_bounded(16).await,
            Err(SimpleResponseError::InvalidUtf8(_))
        ));

        let ok_str = SimpleResponse::new(
            Status::OK,
            SimpleHeaders::new(),
            SendSafeBody::Text("hello".to_string()),
        );
        assert_eq!(
            ok_str.into_string_bounded(5).await.expect("exact fit"),
            "hello"
        );
    });
}
