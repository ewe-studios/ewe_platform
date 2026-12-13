//! Relay Server gallery data through the Foundation HTTP client.

use std::{io, time::Duration};

use foundation_context::{timer::with_timeout, Ctx};
use foundation_netio::{
    http::{ClientRequestBuilder, NativeHttpClient},
    shared::client::{body_reader::AsyncSendSafeBody, CompressionConfig, SystemDnsResolver},
};
use foundation_ui_http::http::{
    native::writer::{render_message, send_not_found, send_text, ResponseWriter, WriterConfig},
    Connection, ConnectionResult, Http11Chunk, ServeOutcome, SimpleHeader, SimpleHeaders,
    SimpleIncomingRequest, SimpleMethod, SimpleOutgoingResponse, Status,
};
use futures_util::StreamExt;
use url::Url;

use super::Error;

#[derive(Clone)]
pub(super) struct Upstream {
    client: NativeHttpClient<SystemDnsResolver>,
    endpoint: Url,
    timeout: Duration,
}

impl Upstream {
    pub(super) fn new(endpoint: Url, timeout_ms: Option<u32>) -> Result<Self, Error> {
        if !matches!(endpoint.scheme(), "http" | "https")
            || endpoint.host().is_none()
            || !endpoint.username().is_empty()
            || endpoint.password().is_some()
            || endpoint.fragment().is_some()
        {
            return Err(
                "Use an HTTP or HTTPS snapshot URL without credentials or a fragment".into(),
            );
        }
        let timeout = timeout_ms.map_or_else(
            || crate::GalleryConfig::default().request_timeout,
            |ms| Duration::from_millis(u64::from(ms)),
        );
        let client = NativeHttpClient::new(SystemDnsResolver)
            .max_redirects(0)
            .full_body_threshold(0)
            .compression(CompressionConfig::disabled());
        Ok(Self {
            client,
            endpoint,
            timeout,
        })
    }

    pub(super) fn snapshot(
        &self,
        ctx: Ctx,
        request: SimpleIncomingRequest,
        conn: Connection,
    ) -> ConnectionResult {
        self.serve(self.endpoint.clone(), ctx, request, conn)
    }

    pub(super) fn image(
        &self,
        ctx: Ctx,
        request: SimpleIncomingRequest,
        conn: Connection,
    ) -> ConnectionResult {
        let path = request.request_url.path();
        if !path
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"/_.-".contains(&byte))
            || path.split('/').any(|segment| segment == "..")
        {
            return send_not_found(conn, &ctx);
        }
        let Ok(location) = self.endpoint.join(&request.request_url.url) else {
            return send_not_found(conn, &ctx);
        };
        self.serve(location, ctx, request, conn)
    }

    fn serve(
        &self,
        location: Url,
        ctx: Ctx,
        request: SimpleIncomingRequest,
        conn: Connection,
    ) -> ConnectionResult {
        let upstream = self.clone();
        ConnectionResult::Async(Box::pin(async move {
            let mut headers = SimpleHeaders::from([
                (SimpleHeader::CONNECTION, vec!["close".into()]),
                (SimpleHeader::ACCEPT_ENCODING, vec!["identity".into()]),
            ]);
            if let Some(values) = request.headers.get(&SimpleHeader::IF_NONE_MATCH) {
                headers.insert(SimpleHeader::IF_NONE_MATCH, values.clone());
            }
            let mut response_started = false;
            let relay = upstream.relay(
                &location,
                headers,
                &ctx,
                conn.clone(),
                &mut response_started,
            );
            match with_timeout(relay, upstream.timeout, &ctx).await {
                Ok(Ok(())) => {}
                Ok(Err(error)) => tracing::warn!(%error, "The Gallery upstream request failed"),
                Err(error) => tracing::warn!(%error, "The Gallery upstream request timed out"),
            }
            if !response_started {
                let result = send_text(conn, 502, "Gallery service unavailable", &ctx);
                return match result.split() {
                    Ok(write) => write.await,
                    Err(outcome) => outcome,
                };
            }
            ServeOutcome::Close(None)
        }))
    }

    async fn relay(
        &self,
        location: &Url,
        headers: SimpleHeaders,
        ctx: &Ctx,
        conn: Connection,
        response_started: &mut bool,
    ) -> Result<(), Error> {
        let request =
            ClientRequestBuilder::new(SimpleMethod::GET, location.as_str())?.headers(headers);
        let request = self.client.request(request)?.with_async_body_reader();
        let (response, socket, _) = request.send_detached_async().await?;
        let (status, headers, body) = response.into_parts();
        if (300..400).contains(&status.clone().into_usize()) && status != Status::NotModified {
            return Err("The Gallery snapshot source redirected the request".into());
        }
        let success = (200..300).contains(&status.clone().into_usize());
        let has_body = success && !matches!(status, Status::NoContent | Status::ResetContent);
        let mut reply = SimpleHeaders::from([
            (SimpleHeader::CONNECTION, vec!["close".into()]),
            (SimpleHeader::CACHE_CONTROL, vec!["no-store".into()]),
        ]);
        for header in [SimpleHeader::ETAG, SimpleHeader::LAST_MODIFIED] {
            if let Some(values) = headers.get(&header) {
                reply.insert(header, values.clone());
            }
        }
        if success {
            if let Some(values) = headers.get(&SimpleHeader::CONTENT_TYPE) {
                reply.insert(SimpleHeader::CONTENT_TYPE, values.clone());
            }
        }
        if has_body {
            reply.insert(SimpleHeader::TRANSFER_ENCODING, vec!["chunked".into()]);
        }
        let head = render_message(
            SimpleOutgoingResponse::builder()
                .with_status(status)
                .with_headers(reply)
                .build()?,
        )
        .map_err(io::Error::other)?;
        let mut writer = ResponseWriter::new(conn, WriterConfig::default(), ctx.clone());
        *response_started = true;
        writer.write_all(&head).await?;
        if has_body {
            socket.set_nonblocking(true)?;
            let mut body = AsyncSendSafeBody::from(body);
            if let Some(wake) = socket.read_wake_source() {
                body = body.with_read_wake(wake);
            }
            while let Some(chunk) = body.next().await {
                let chunk = chunk?;
                if !chunk.is_empty() {
                    writer
                        .write_all(&Http11Chunk::Chunked(chunk).render())
                        .await?;
                }
            }
            // A read or write error must leave the response incomplete.
            writer
                .write_all(&Http11Chunk::Chunked(Vec::new()).render())
                .await?;
        }
        writer.flush().await?;
        Ok(())
    }
}
