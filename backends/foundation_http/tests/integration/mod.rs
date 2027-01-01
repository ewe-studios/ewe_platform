//! Integration tests exercising `RouteParams` and `HttpMiddleware` across
//! `ServeWriter` (`wasm-test`) and chained native middleware pipelines.

#[cfg(feature = "wasm-test")]
mod wasm_writer_integration {
    use std::io::Read;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    use foundation_http::shared::app::HttpApp;
    use foundation_http::shared::context::Ctx;
    use foundation_http::shared::middleware::{
        CompressionConfig, CompressionMiddleware, CorsConfig, CorsMiddleware, CsrfConfig,
        CsrfMiddleware, HttpMiddleware, ResponseSummary,
    };
    use foundation_http::shared::router::RouteParams;
    use foundation_http::shared::serve::{respond_to_buffer, ConnectionResult, ServeWriter, ServeWriterFactory};
    use foundation_http::wasm::serve_writer::handle_request_with_bag;
    use foundation_http::{
        Proto, SimpleHeader, SimpleHeaders, SimpleIncomingRequest, SimpleMethod,
    };

    struct CountComplete(Arc<AtomicUsize>);
    impl HttpMiddleware for CountComplete {
        fn on_response_complete(&self, _ctx: &Ctx, _summary: &ResponseSummary) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
    }

    struct ParamWriterHandler;
    impl ServeWriterFactory for ParamWriterHandler {
        fn create(_ctx: &Ctx) -> Self {
            Self
        }
    }
    impl ServeWriter for ParamWriterHandler {
        fn serve_writer(
            &self,
            _ctx: &Ctx,
            req: SimpleIncomingRequest,
            conn: &mut dyn std::io::Write,
        ) -> ConnectionResult {
            let params = req
                .extensions
                .as_ref()
                .and_then(|ext| ext.get::<RouteParams>())
                .cloned()
                .unwrap_or_default();
            let id = params.parse::<u64>("id").unwrap_or(0);
            let body = format!("item-{id}:{}", "payload ".repeat(32));
            let mut writer = conn;
            let _ = respond_to_buffer::text(&mut writer, 200, &body);
            ConnectionResult::Keep
        }
    }

    #[test]
    fn wasm_writer_preserves_route_params_and_runs_full_middleware_pipeline() {
        let completed = Arc::new(AtomicUsize::new(0));
        let mut app = HttpApp::<Arc<dyn ServeWriter>>::new_writer();
        app.middleware(CountComplete(Arc::clone(&completed)));
        app.middleware(CorsMiddleware::new(
            CorsConfig::restrictive()
                .with_origin("https://web.example.com")
                .with_credentials(),
        ));
        app.middleware(CsrfMiddleware::new(
            CsrfConfig::strict().with_allowed_origin("https://web.example.com"),
        ));
        app.middleware(CompressionMiddleware::new(
            CompressionConfig::new().with_min_size(32),
        ));
        app.route_writer::<ParamWriterHandler>(SimpleMethod::GET, "/items/:id");

        let mut headers = SimpleHeaders::new();
        headers.insert(
            SimpleHeader::custom("Origin"),
            vec!["https://web.example.com".to_string()],
        );
        headers.insert(
            SimpleHeader::custom("Sec-Fetch-Site"),
            vec!["cross-site".to_string()],
        );
        headers.insert(
            SimpleHeader::custom("Accept-Encoding"),
            vec!["gzip".to_string()],
        );

        let req = SimpleIncomingRequest::builder()
            .with_parsed_url("https://api.example.com/items/77")
            .with_method(SimpleMethod::GET)
            .with_proto(Proto::HTTP11)
            .with_headers(headers)
            .build()
            .expect("valid request");

        let resp = handle_request_with_bag(Ctx::host(), &app, req).expect("dispatch ok");
        assert_eq!(resp.status, 200);
        assert_eq!(completed.load(Ordering::SeqCst), 1);

        let header_map: std::collections::HashMap<String, String> = resp
            .headers
            .iter()
            .map(|(k, v)| (k.to_ascii_lowercase(), v.clone()))
            .collect();
        assert_eq!(
            header_map.get("access-control-allow-origin").map(String::as_str),
            Some("https://web.example.com")
        );
        assert_eq!(
            header_map.get("content-encoding").map(String::as_str),
            Some("gzip")
        );

        let body_bytes = resp.body.expect("compressed body");
        let mut decoder = flate2::read::GzDecoder::new(&body_bytes[..]);
        let mut decoded = String::new();
        decoder.read_to_string(&mut decoded).expect("gunzip");
        assert_eq!(decoded, format!("item-77:{}", "payload ".repeat(32)));
    }
}
