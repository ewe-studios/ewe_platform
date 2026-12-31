//! Control Chromium when a Mac test guard owns the process.

use std::{io, net::SocketAddr, time::Duration};

use foundation_context::Ctx;
use foundation_netio::{
    http::{ClientRequestBuilder, NativeHttpClient},
    shared::{
        client::{body_reader::collect_bytes_async, ClientConfig, SystemDnsResolver},
        http::{SimpleMethod, Status},
    },
};
use serde::Deserialize;
use serde_json::json;

use crate::{
    cdp::{attach_target, backend::CdpBackend},
    BrowserError, Page, Result, RpcEngine, RpcEngineConfig, WireProtocol,
};

/// A loopback connection to Chromium under test supervision.
///
/// The caller starts the browser and keeps the window and process guard active.
pub struct SupervisedChromium<'ctx> {
    engine: RpcEngine,
    ctx: &'ctx Ctx,
    timeout: Duration,
}

#[derive(Deserialize)]
struct Protocol {
    domains: Vec<Domain>,
}

#[derive(Deserialize)]
struct Domain {
    domain: String,
    #[serde(default)]
    commands: Vec<Command>,
}

#[derive(Deserialize)]
struct Command {
    name: String,
    #[serde(default)]
    parameters: Vec<Parameter>,
}

#[derive(Deserialize)]
struct Parameter {
    name: String,
}

impl<'ctx> SupervisedChromium<'ctx> {
    /// Verify the browser supports opening a window without activating it.
    ///
    /// # Errors
    /// The address is invalid, the browser protocol rejects the connection, or focus control is absent.
    pub async fn connect(
        address: SocketAddr,
        websocket_path: &str,
        ctx: &'ctx Ctx,
        config: RpcEngineConfig,
    ) -> Result<Self> {
        if !address.ip().is_loopback() || !websocket_path.starts_with("/devtools/browser/") {
            return Err(BrowserError::Connect(
                "Expected a supervised loopback Chromium endpoint".into(),
            ));
        }
        let timeout = config.call_timeout();
        let client = NativeHttpClient::new(SystemDnsResolver).config(
            ClientConfig::default()
                .with_connect_timeout(timeout)
                .with_read_timeout(timeout),
        );
        let route = format!("http://{address}/json/protocol");
        let request =
            ClientRequestBuilder::new(SimpleMethod::GET, &route).map_err(io::Error::other)?;
        let (response, conn, _) = client
            .request(request)
            .map_err(io::Error::other)?
            .send_detached_async()
            .await
            .map_err(io::Error::other)?;
        let (status, _, body) = response.into_parts();
        if status != Status::OK {
            return Err(BrowserError::Connect(format!(
                "Chromium protocol discovery returned {status:?}"
            )));
        }
        conn.set_nonblocking(true)?;
        let mut body = body.to_async();
        if let Some(wake) = conn.read_wake_source() {
            body = body.with_read_wake(wake);
        }
        let data = collect_bytes_async(body).await.map_err(io::Error::other)?;
        let protocol: Protocol = serde_json::from_slice(&data)?;
        let focus = protocol
            .domains
            .iter()
            .find(|domain| domain.domain == "Target")
            .and_then(|domain| {
                domain
                    .commands
                    .iter()
                    .find(|command| command.name == "createTarget")
            })
            .is_some_and(|command| {
                command
                    .parameters
                    .iter()
                    .any(|parameter| parameter.name == "focus")
            });
        if !focus {
            return Err(BrowserError::Unsupported {
                browser: "Chromium",
                operation: "create a window without activation",
            });
        }
        let url = format!("ws://{address}{websocket_path}");
        Ok(Self {
            engine: RpcEngine::connect(&url, config)?,
            ctx,
            timeout,
        })
    }

    /// Open a visible Chromium window without requesting focus.
    ///
    /// # Errors
    /// Chromium rejects target creation or the page session fails.
    pub fn open_window(&self) -> Result<Page<'_>> {
        let target = attach_target(
            &self.engine,
            json!({
                "url": "about:blank", "newWindow": true, "background": false, "focus": false
            }),
        )?;
        let backend = CdpBackend::for_session(
            &self.engine,
            self.ctx,
            self.timeout,
            target.target_id,
            target.session_id,
            None,
        )?;
        Ok(Page::from_chromium(backend, self.ctx))
    }

    /// Request a normal exit. The process guard verifies shutdown.
    ///
    /// # Errors
    /// Chromium rejects the command.
    pub fn close(self) -> Result<()> {
        match self.engine.call("Browser.close", json!({}), None) {
            Ok(_) | Err(BrowserError::ConnectionLost { .. }) => Ok(()),
            Err(error) => Err(error),
        }
    }
}
