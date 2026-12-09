//! The golden wire form of a multipart request body.

use std::sync::Arc;

use foundation_context::{Ctx, MonotonicClock};
use foundation_deployment::providers::common::{MultipartBody, MultipartPart};

#[test]
fn an_upload_needs_a_boundary() {
    let body = MultipartBody::new().with_part(MultipartPart::new("notes", b"hello"));
    let error = body.encode().expect_err("an unset boundary must fail");
    assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
}

#[test]
fn separate_uploads_keep_the_payload_and_use_fresh_boundaries() {
    let ctx = Ctx::with_seed(Arc::new(MonotonicClock::new()), 17);
    let content = b"notes\r\n--ewe-platform-boundary-1f3c9a\r\n";
    let body = MultipartBody::new().with_part(MultipartPart::new("notes", content));
    let first = body
        .clone()
        .with_random_boundary(&ctx)
        .expect("generate a boundary");
    let second = body
        .with_random_boundary(&ctx)
        .expect("generate another boundary");
    assert_ne!(first.boundary, second.boundary);
    for body in [first, second] {
        let (content_type, bytes) = body.encode().expect("encode the upload");
        assert_eq!(
            content_type,
            format!("multipart/form-data; boundary={}", body.boundary)
        );
        assert!(bytes.windows(content.len()).any(|window| window == content));
    }
}

#[test]
fn multipart_encodes_named_parts() {
    let body = MultipartBody::new()
        .with_boundary("B")
        .with_part(
            MultipartPart::new("metadata", br#"{"main_module":"index.js"}"#.to_vec())
                .with_content_type("application/json"),
        )
        .with_part(
            MultipartPart::new("files", b"export default {}".to_vec())
                .with_filename("index.js")
                .with_content_type("application/javascript+module"),
        );
    let (content_type, bytes) = body.encode().expect("multipart body encodes");
    assert_eq!(content_type, "multipart/form-data; boundary=B");
    let text = String::from_utf8(bytes).expect("the body is text");
    assert!(text.contains(
        "--B\r\nContent-Disposition: form-data; name=\"metadata\"\r\nContent-Type: application/json\r\n\r\n{\"main_module\":\"index.js\"}\r\n"
    ));
    assert!(text.contains(
        "--B\r\nContent-Disposition: form-data; name=\"files\"; filename=\"index.js\"\r\nContent-Type: application/javascript+module\r\n\r\nexport default {}\r\n"
    ));
    assert!(text.ends_with("--B--\r\n"));
}
