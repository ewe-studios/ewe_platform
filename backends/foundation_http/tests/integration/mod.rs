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

    #[test]
    fn wasm_writer_runs_cors_and_completion_hooks_on_404_and_405() {
        use std::sync::Mutex;

        struct StatusRecorder(Arc<Mutex<Vec<u16>>>);
        impl HttpMiddleware for StatusRecorder {
            fn on_response_complete(&self, _ctx: &Ctx, summary: &ResponseSummary) {
                let code = u16::try_from(summary.status.clone().into_usize()).unwrap_or(0);
                self.0.lock().expect("status lock").push(code);
            }
        }

        let recorded = Arc::new(Mutex::new(Vec::new()));
        let mut app = HttpApp::<Arc<dyn ServeWriter>>::new_writer();
        app.middleware(StatusRecorder(Arc::clone(&recorded)));
        app.middleware(CorsMiddleware::new(
            CorsConfig::restrictive().with_origin("https://web.example.com"),
        ));
        app.route_writer::<ParamWriterHandler>(SimpleMethod::GET, "/items/:id");

        let mut headers = SimpleHeaders::new();
        headers.insert(
            SimpleHeader::custom("Origin"),
            vec!["https://web.example.com".to_string()],
        );

        // 404 Not Found
        let req_404 = SimpleIncomingRequest::builder()
            .with_parsed_url("https://api.example.com/missing")
            .with_method(SimpleMethod::GET)
            .with_proto(Proto::HTTP11)
            .with_headers(headers.clone())
            .build()
            .expect("valid 404 request");
        let resp_404 = handle_request_with_bag(Ctx::host(), &app, req_404).expect("dispatch 404");
        assert_eq!(resp_404.status, 404);
        let h404: std::collections::HashMap<String, String> = resp_404
            .headers
            .iter()
            .map(|(k, v)| (k.to_ascii_lowercase(), v.clone()))
            .collect();
        assert_eq!(
            h404.get("access-control-allow-origin").map(String::as_str),
            Some("https://web.example.com")
        );

        // 405 Method Not Allowed
        let req_405 = SimpleIncomingRequest::builder()
            .with_parsed_url("https://api.example.com/items/10")
            .with_method(SimpleMethod::POST)
            .with_proto(Proto::HTTP11)
            .with_headers(headers)
            .build()
            .expect("valid 405 request");
        let resp_405 = handle_request_with_bag(Ctx::host(), &app, req_405).expect("dispatch 405");
        assert_eq!(resp_405.status, 405);
        let h405: std::collections::HashMap<String, String> = resp_405
            .headers
            .iter()
            .map(|(k, v)| (k.to_ascii_lowercase(), v.clone()))
            .collect();
        assert_eq!(
            h405.get("access-control-allow-origin").map(String::as_str),
            Some("https://web.example.com")
        );
        assert!(h405.contains_key("allow"));

        assert_eq!(*recorded.lock().expect("status lock"), vec![404, 405]);
    }

    #[test]
    fn wasm_writer_short_circuit_applies_gzip_encoder() {
        use foundation_http::shared::middleware::{BoxFuture, RequestAction};
        use foundation_http::{SendSafeBody, SimpleOutgoingResponse, Status};

        struct LargeShortCircuit(String);
        impl HttpMiddleware for LargeShortCircuit {
            fn on_request<'a>(
                &'a self,
                _ctx: &'a Ctx,
                _req: &'a mut SimpleIncomingRequest,
            ) -> BoxFuture<'a, RequestAction> {
                let body = self.0.clone();
                Box::pin(async move {
                    let resp = SimpleOutgoingResponse::builder()
                        .with_status(Status::Forbidden)
                        .add_header(SimpleHeader::CONTENT_TYPE, "text/plain")
                        .with_body(SendSafeBody::Text(body))
                        .build()
                        .expect("valid short-circuit response");
                    RequestAction::ShortCircuit(resp)
                })
            }
        }

        let payload = "short-circuit compressed body payload! ".repeat(24);
        let mut app = HttpApp::<Arc<dyn ServeWriter>>::new_writer();
        app.middleware(CompressionMiddleware::new(
            CompressionConfig::new().with_min_size(16),
        ));
        app.middleware(LargeShortCircuit(payload.clone()));
        app.route_writer::<ParamWriterHandler>(SimpleMethod::GET, "/items/:id");

        let mut headers = SimpleHeaders::new();
        headers.insert(
            SimpleHeader::custom("Accept-Encoding"),
            vec!["gzip".to_string()],
        );
        let req = SimpleIncomingRequest::builder()
            .with_parsed_url("https://api.example.com/items/1")
            .with_method(SimpleMethod::GET)
            .with_proto(Proto::HTTP11)
            .with_headers(headers)
            .build()
            .expect("valid request");

        let resp = handle_request_with_bag(Ctx::host(), &app, req).expect("dispatch ok");
        assert_eq!(resp.status, 403);
        let header_map: std::collections::HashMap<String, String> = resp
            .headers
            .iter()
            .map(|(k, v)| (k.to_ascii_lowercase(), v.clone()))
            .collect();
        assert_eq!(
            header_map.get("content-encoding").map(String::as_str),
            Some("gzip")
        );

        let body_bytes = resp.body.expect("gzip body");
        let mut decoder = flate2::read::GzDecoder::new(&body_bytes[..]);
        let mut decoded = String::new();
        decoder.read_to_string(&mut decoded).expect("gunzip short-circuit body");
        assert_eq!(decoded, payload);
    }
}
