//! Open the greeting application in a native desktop window.

#[path = "../application.rs"]
#[allow(
    dead_code,
    unused_imports,
    reason = "The test server uses the other shared items"
)]
mod application;

use std::sync::{Arc, Mutex, PoisonError};

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use foundation_netio::shared::client::collect_bytes_from_send_safe;
use foundation_netio::PreparedRequestBuilder;
use foundation_ui_native::desktop::{
    point, px, run_remote_action, size, Bounds, LaunchAssets, TitlebarOptions, WindowBounds,
    WindowOptions,
};
use foundation_ui_native::{CoreError, HostTransport};
use foundation_ui_wire::WireLimits;

#[derive(Default)]
struct HttpActionTransport {
    endpoint: String,
    hello: Mutex<Option<Vec<u8>>>,
}

impl HttpActionTransport {
    fn new(endpoint: String) -> Self {
        Self {
            endpoint,
            hello: Mutex::new(None),
        }
    }
}

fn transport_error(detail: impl ToString) -> CoreError {
    CoreError::Transport {
        detail: detail.to_string(),
    }
}

#[async_trait::async_trait]
impl HostTransport for HttpActionTransport {
    async fn send(&self, request: Vec<u8>) -> Result<Option<Vec<u8>>, CoreError> {
        let frame = foundation_ui_wire::read_frame(&request, &WireLimits::default())
            .map_err(transport_error)?;
        let body = frame
            .kind_as_frame_request()
            .ok_or_else(|| transport_error("Expected an action request frame"))?;
        let hello = body.hello().is_some();
        let mut builder = PreparedRequestBuilder::post(&format!("{}/action", self.endpoint))
            .map_err(transport_error)?
            .header(
                foundation_netio::shared::http::SimpleHeader::custom("content-type"),
                "application/vnd.ewe.frame",
            )
            .body_bytes(request.clone());
        if !hello {
            let attachment = self
                .hello
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .clone()
                .ok_or_else(|| transport_error("The action connection has no hello"))?;
            builder = builder.header(
                foundation_netio::shared::http::SimpleHeader::custom("x-ewe-hello"),
                URL_SAFE_NO_PAD.encode(attachment),
            );
        }
        let response = foundation_netio::default_http_client()
            .send_async(builder.build())
            .await
            .map_err(transport_error)?;
        if !(200..300).contains(&response.get_status().into_usize()) {
            return Err(CoreError::Transport {
                detail: format!("The action route returned {}", response.get_status()),
            });
        }
        let (_, _, body) = response.into_parts();
        if hello {
            *self.hello.lock().unwrap_or_else(PoisonError::into_inner) = Some(request);
        }
        let mut bytes = collect_bytes_from_send_safe(body);
        // The fixture action route writes one length-prefixed frame.
        if bytes.len() >= 8 && &bytes[4..8] == b"EWF1" {
            let size = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]) as usize;
            if size == bytes.len() - 4 {
                bytes.drain(..4);
            }
        }
        Ok(Some(bytes))
    }
}

#[foundation_core::valtron::valtron(seed = 0)]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let endpoint = match args.next().as_deref() {
        Some("--server") => args.next().ok_or("The server option needs an endpoint")?,
        Some(_) => return Err("Use foundation-desktop-greeting --server URL".into()),
        None => return Err("Use foundation-desktop-greeting --server URL".into()),
    };
    if args.next().is_some() {
        return Err("Unexpected desktop argument".into());
    }

    let launch = LaunchAssets::new(
        foundation_resources::bundled_desktop_launch!(),
        "Greeting startup artwork",
    );
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds {
            origin: point(px(100.0), px(100.0)),
            size: size(px(570.0), px(600.0)),
        })),
        titlebar: Some(TitlebarOptions {
            title: Some("Greeting".into()),
            ..Default::default()
        }),
        ..Default::default()
    };
    let transport = Arc::new(HttpActionTransport::new(endpoint));
    run_remote_action(
        transport,
        "greeting_form".into(),
        options,
        application::greeting_theme(),
        launch,
    )?;
    Ok(())
}
