//! Check an interrupted Server image transfer through the standalone host.

use std::sync::Arc;

use foundation_netio::{
    http::NativeHttpClient,
    shared::{
        client::{HttpClient, SystemDnsResolver},
        http::ChunkStateError,
    },
    PreparedRequestBuilder,
};
use foundation_ui_native::infrastructure::testing::{
    ServerStub, SimpleHeader, SimpleHeaders, SimpleMethod, SimpleResponse, Status,
};
use futures_util::StreamExt;

use super::startup::GalleryProcess;

#[crate::spec::valtron::test]
async fn interrupted_server_image_reports_an_incomplete_body() {
    const IMAGE_PATH: &str = "/images/interrupted.png";
    const IMAGE: &[u8; 32] = b"partial image and missing suffix";
    const PREFIX: &[u8; 13] = b"partial image";

    let mut source =
        ServerStub::start(foundation_core::env::host(), None).expect("start the Server fixture");
    source
        .register_interrupted_response(
            SimpleMethod::GET,
            IMAGE_PATH,
            SimpleResponse::new(
                Status::OK,
                SimpleHeaders::from([(SimpleHeader::CONTENT_TYPE, vec!["image/png".into()])]),
                Arc::from(IMAGE.as_slice()),
            ),
            PREFIX.len(),
        )
        .expect("register the interrupted image");
    let snapshot = format!("{}/api/gallery/gallery/snapshot", source.endpoint());
    let (_host, endpoint) = blocking::unblock(move || GalleryProcess::start(Some(&snapshot)))
        .await
        .expect("start the Gallery host");

    let request = PreparedRequestBuilder::get(&format!("{endpoint}{IMAGE_PATH}"))
        .expect("build the image request")
        .build();
    let (status, _, mut body) = NativeHttpClient::new(SystemDnsResolver)
        .full_body_threshold(0)
        .send_async(request)
        .await
        .expect("read the image response head")
        .into_async_parts();
    assert_eq!(status, Status::OK);

    let mut received = Vec::new();
    let error = loop {
        match body.next().await {
            Some(Ok(part)) => received.extend(part),
            Some(Err(error)) => break error,
            None => panic!("the relay reported a complete body after an upstream interruption"),
        }
    };
    assert_eq!(received, PREFIX);
    assert_eq!(
        error.to_string(),
        ChunkStateError::ChunkSizeNotFound.to_string()
    );
    source.shutdown().await.expect("stop the Server fixture");
}
