//! Select HTML or native frames for a request-aware rendered view.

use crate::{
    accept::{representation, IndexRepresentation},
    delivery,
    http::{self, Connection, ConnectionResult, Serve, SimpleHeader, Status},
    response::MountObserver,
    Html, Response, ViewBody, ViewError, ViewRequest,
};
use foundation_netio::shared::http::SimpleResponse;
use foundation_ui_runtime::view::MountedView;
use std::{future::Future, sync::Arc};

const INDEX_VARY: &str = "Accept, X-Ewe-Hello";

/// Selects the browser policy for an HTML document that uses shared memory.
#[derive(Clone, Copy, Debug)]
pub enum DocumentIsolation {
    /// Isolates the opener to the same origin and requires permission for cross-origin resources.
    RequireCorp,
}

/// Selects the representation of content supplied by an application renderer.
pub struct MediaHtmlRoute<F> {
    render: Arc<F>,
    wrap_html: Option<DocumentWrapper>,
    document_isolation: Option<DocumentIsolation>,
    observe_mount: Option<MountObserver>,
}

#[derive(Clone, Copy)]
enum DocumentWrapper {
    Static(fn(Html) -> Html),
    Request(fn(Html, &http::SimpleUrl) -> Html),
}

impl<F, Fut> MediaHtmlRoute<F>
where
    F: Fn(ViewRequest) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = Result<Html, ViewError>> + Send,
{
    /// Creates a route that writes the rendered view as HTML or an Ewe frame.
    #[must_use]
    pub fn new(render: F) -> Self {
        Self {
            render: Arc::new(render),
            wrap_html: None,
            document_isolation: None,
            observe_mount: None,
        }
    }

    /// Applies the application's wrapper to the HTML representation.
    #[must_use]
    pub fn with_document(mut self, wrap_html: fn(Html) -> Html) -> Self {
        self.wrap_html = Some(DocumentWrapper::Static(wrap_html));
        self
    }

    /// Wrap an HTML view with document settings from its request URL.
    #[must_use]
    pub fn with_request_document(mut self, wrap_html: fn(Html, &http::SimpleUrl) -> Html) -> Self {
        self.wrap_html = Some(DocumentWrapper::Request(wrap_html));
        self
    }

    /// Sets the isolation policy for successful HTML documents.
    #[must_use]
    pub fn with_document_isolation(mut self, isolation: DocumentIsolation) -> Self {
        self.document_isolation = Some(isolation);
        self
    }

    /// Observe the real mount after a native frame passes encoding.
    /// The observer uses the same request context as the renderer.
    /// An observer error prevents the response from being sent.
    #[must_use]
    pub fn with_mounted_view(
        mut self,
        observe: fn(&http::Ctx, MountedView) -> Result<(), ViewError>,
    ) -> Self {
        self.observe_mount = Some(observe);
        self
    }

    /// Runs the renderer for this request and returns its status, headers, and body.
    ///
    /// The caller can stream the body to a writer. An unacceptable request has
    /// status 406 and no body. Connection framing is set by the HTTP writer.
    ///
    /// # Errors
    /// Returns a capability or rendering error.
    pub async fn respond(
        &self,
        ctx: &http::Ctx,
        request: http::SimpleIncomingRequest,
    ) -> Result<SimpleResponse<Option<ViewBody>>, ViewError> {
        let mut headers =
            http::SimpleHeaders::from([(SimpleHeader::VARY, vec![INDEX_VARY.into()])]);
        let Some(representation) = representation(&request.headers) else {
            return Ok(SimpleResponse::new(Status::NotAcceptable, headers, None));
        };
        let request_document = match (representation, self.wrap_html) {
            (IndexRepresentation::Html, Some(DocumentWrapper::Request(wrap))) => {
                Some((wrap, request.request_url.clone()))
            }
            _ => None,
        };
        let request = ViewRequest::new(ctx, request)?;
        let session = request.session();
        let content = (self.render)(request).await?;
        let response = match representation {
            IndexRepresentation::Html => Response::html(match (self.wrap_html, request_document) {
                (Some(DocumentWrapper::Static(wrap)), _) => wrap(content),
                (_, Some((wrap, url))) => wrap(content, &url),
                _ => content,
            }),
            IndexRepresentation::Frame => {
                match self.observe_mount.filter(|_| session.is_native()) {
                    Some(observe) => Response::frame(session.mounted_frame(&content, observe)?),
                    None => Response::frame(content),
                }
            }
        };
        let document = matches!(&response, Response::Html(tree) if
            tree.tag.as_ref().and_then(|tag| tag.name()).is_some_and(|name| name.eq_ignore_ascii_case("html")));
        headers.insert(
            SimpleHeader::CONTENT_TYPE,
            vec![response.media_type().to_owned()],
        );
        if let (true, Some(DocumentIsolation::RequireCorp)) = (document, self.document_isolation) {
            headers.insert(
                SimpleHeader::custom("Cross-Origin-Opener-Policy"),
                vec!["same-origin".into()],
            );
            headers.insert(
                SimpleHeader::custom("Cross-Origin-Embedder-Policy"),
                vec!["require-corp".into()],
            );
        }
        let body = session.body(response);
        let body = if document { body.for_document() } else { body };
        Ok(SimpleResponse::new(Status::OK, headers, Some(body)))
    }
}

impl<F, Fut> Serve for MediaHtmlRoute<F>
where
    F: Fn(ViewRequest) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = Result<Html, ViewError>> + Send + 'static,
{
    fn serve(
        &self,
        ctx: http::Ctx,
        request: http::SimpleIncomingRequest,
        connection: Connection,
    ) -> ConnectionResult {
        let route = Self {
            render: Arc::clone(&self.render),
            wrap_html: self.wrap_html,
            document_isolation: self.document_isolation,
            observe_mount: self.observe_mount,
        };
        ConnectionResult::Async(Box::pin(async move {
            match route.respond(&ctx, request).await {
                Ok(response) => delivery::send_prepared_view(ctx, connection, response).await,
                Err(error) => delivery::error_response(&ctx, connection, error).await,
            }
        }))
    }
}
