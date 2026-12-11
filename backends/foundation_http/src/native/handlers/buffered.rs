//! Serve a typed response with a reusable in-memory body.

use foundation_netio::shared::http::{
    SimpleHeader, SimpleIncomingRequest, SimpleOutgoingResponse, SimpleResponse,
};

use crate::{
    native::writer::{render_message, write_response, ResponseWriter, WriterConfig},
    Connection, ConnectionResult, Ctx, Serve,
};

/// An HTTP handler for response bytes that are already in memory.
#[derive(Clone)]
pub struct BufferedResponse<B> {
    head: Vec<u8>,
    body: B,
}

impl<B: AsRef<[u8]>> BufferedResponse<B> {
    /// Prepare the response head once and retain the body for future requests.
    ///
    /// # Errors
    /// Returns an error when the response head cannot be rendered.
    pub fn new(response: SimpleResponse<B>) -> Result<Self, String> {
        let (status, mut headers, body) = response.into_parts();
        headers.insert(
            SimpleHeader::CONTENT_LENGTH,
            vec![body.as_ref().len().to_string()],
        );
        let message = SimpleOutgoingResponse::builder()
            .with_status(status)
            .with_headers(headers)
            .build()
            .map_err(|error| error.to_string())?;
        Ok(Self {
            head: render_message(message)?,
            body,
        })
    }
}

impl<B: AsRef<[u8]> + Clone + Send + Sync + 'static> BufferedResponse<B> {
    /// Write this reply to a connection after the handler reads the request.
    #[must_use]
    pub fn send(&self, ctx: Ctx, conn: Connection) -> ConnectionResult {
        let writer = ResponseWriter::new(conn, WriterConfig::default(), ctx);
        ConnectionResult::Async(Box::pin(write_response(
            writer,
            self.head.clone(),
            self.body.clone(),
        )))
    }
}

impl<B: AsRef<[u8]> + Clone + Send + Sync + 'static> Serve for BufferedResponse<B> {
    fn serve(
        &self,
        ctx: Ctx,
        _request: SimpleIncomingRequest,
        conn: Connection,
    ) -> ConnectionResult {
        self.send(ctx, conn)
    }
}
