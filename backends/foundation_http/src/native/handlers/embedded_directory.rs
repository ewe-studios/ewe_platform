//! Native `Serve` implementation for [`EmbeddedDirectoryHandler`].

use foundation_core::io::ioutils::SharedByteBufferStream;
use foundation_netio::netcap::RawStream;
use foundation_netio::shared::http::{SimpleHeader, SimpleIncomingRequest};

use crate::native::serve::Serve;
use crate::native::writer::{
    render_head, send_not_found, send_text, write_response, ResponseWriter, WriterConfig,
};
use crate::shared::context::Ctx;
use crate::shared::handlers::embedded_directory::ResolvedAsset;
pub use crate::shared::handlers::EmbeddedDirectoryHandler;
use crate::shared::serve::ConnectionResult;

impl Serve for EmbeddedDirectoryHandler {
    fn serve(
        &self,
        ctx: Ctx,
        req: SimpleIncomingRequest,
        conn: SharedByteBufferStream<RawStream>,
    ) -> ConnectionResult {
        match self.resolve(&req) {
            ResolvedAsset::Found {
                body,
                content_type,
                head_only,
            } => {
                let mut headers = vec![(SimpleHeader::CONTENT_TYPE, content_type.to_string())];
                for (name, value) in self.headers() {
                    headers.push((SimpleHeader::custom(name), value.clone()));
                }
                let head = match render_head(200, &headers, body.len()) {
                    Ok(head) => head,
                    Err(e) => {
                        tracing::error!("Failed to build embedded directory response: {e}");
                        return ConnectionResult::Close(None);
                    }
                };
                let writer = ResponseWriter::new(conn, WriterConfig::default(), ctx);
                if head_only {
                    ConnectionResult::Async(Box::pin(write_response(writer, head, &[][..])))
                } else {
                    ConnectionResult::Async(Box::pin(write_response(writer, head, body)))
                }
            }
            ResolvedAsset::Forbidden => send_text(conn, 403, "Forbidden", &ctx),
            ResolvedAsset::NotFound => send_not_found(conn, &ctx),
        }
    }
}
