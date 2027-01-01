//! Shared test infrastructure for `foundation_codegentools::surface_emit` acceptance tests.

use std::collections::BTreeMap;

use foundation_codegen::{scan_source, ServiceSurfaceIr};
use foundation_codegentools::surface_emit::{
    emit_javascript_client, emit_openapi, emit_rust_client, emit_typescript_client, JsClientConfig,
    OpenApiInfo, OpenApiVersion, RustClientConfig, SurfaceEmitError, TsClientConfig,
};
use swc_common::{sync::Lrc, FileName, SourceMap};
use swc_ecma_ast::EsVersion;
use swc_ecma_parser::{lexer::Lexer, EsSyntax, Parser, StringInput, Syntax};

/// Protocol boundary for surface emission scenarios.
pub trait SurfaceEmitProtocol {
    fn scan(&mut self, source: &str) -> ServiceSurfaceIr;

    fn emit_openapi_spec(
        &mut self,
        ir: &ServiceSurfaceIr,
        version: OpenApiVersion,
        info: &OpenApiInfo,
    ) -> Result<serde_json::Value, SurfaceEmitError>;

    fn emit_ts(
        &mut self,
        ir: &ServiceSurfaceIr,
        config: &TsClientConfig,
    ) -> Result<BTreeMap<String, String>, SurfaceEmitError>;

    fn emit_js(
        &mut self,
        ir: &ServiceSurfaceIr,
        config: &JsClientConfig,
    ) -> Result<BTreeMap<String, String>, SurfaceEmitError>;

    fn emit_rust(
        &mut self,
        ir: &ServiceSurfaceIr,
        config: &RustClientConfig,
    ) -> Result<BTreeMap<String, String>, SurfaceEmitError>;

    fn parse_pure_es2022_module(&self, filename: &str, code: &str) -> Result<(), String>;

    fn parse_rust_module(&self, filename: &str, code: &str) -> Result<(), String>;
}

/// Real protocol driver backed by `foundation_codegentools::surface_emit`.
#[derive(Default)]
pub struct DirectSurfaceEmitDriver;

impl SurfaceEmitProtocol for DirectSurfaceEmitDriver {
    fn scan(&mut self, source: &str) -> ServiceSurfaceIr {
        scan_source(source).expect("fixture Rust source must scan")
    }

    fn emit_openapi_spec(
        &mut self,
        ir: &ServiceSurfaceIr,
        version: OpenApiVersion,
        info: &OpenApiInfo,
    ) -> Result<serde_json::Value, SurfaceEmitError> {
        emit_openapi(ir, version, info)
    }

    fn emit_ts(
        &mut self,
        ir: &ServiceSurfaceIr,
        config: &TsClientConfig,
    ) -> Result<BTreeMap<String, String>, SurfaceEmitError> {
        emit_typescript_client(ir, config)
    }

    fn emit_js(
        &mut self,
        ir: &ServiceSurfaceIr,
        config: &JsClientConfig,
    ) -> Result<BTreeMap<String, String>, SurfaceEmitError> {
        emit_javascript_client(ir, config)
    }

    fn emit_rust(
        &mut self,
        ir: &ServiceSurfaceIr,
        config: &RustClientConfig,
    ) -> Result<BTreeMap<String, String>, SurfaceEmitError> {
        emit_rust_client(ir, config)
    }

    fn parse_pure_es2022_module(&self, filename: &str, code: &str) -> Result<(), String> {
        let cm: Lrc<SourceMap> = Lrc::default();
        let fm = cm.new_source_file(
            Lrc::new(FileName::Custom(filename.to_string())),
            code.to_string(),
        );
        let lexer = Lexer::new(
            Syntax::Es(EsSyntax::default()),
            EsVersion::Es2022,
            StringInput::from(&*fm),
            None,
        );
        let mut parser = Parser::new_from(lexer);
        parser
            .parse_module()
            .map_err(|err| format!("{filename}: {:?}", err.kind()))?;
        let errors = parser.take_errors();
        if let Some(first) = errors.first() {
            return Err(format!("{filename}: {:?}", first.kind()));
        }
        Ok(())
    }

    fn parse_rust_module(&self, filename: &str, code: &str) -> Result<(), String> {
        syn::parse_file(code)
            .map(|_| ())
            .map_err(|err| format!("{filename}: {err}"))
    }
}

/// Shared realistic service fixture covering HTTP, SSE, ConnectRPC, MCP, and schemas.
pub const FULL_SURFACE_FIXTURE: &str = r#"
    #[derive(JsonSchema)]
    /// User profile returned by the API.
    pub struct User {
        pub id: String,
        pub email: String,
        pub nickname: Option<String>,
    }

    #[derive(JsonSchema)]
    pub struct CreateUserRequest {
        pub email: String,
    }

    #[derive(JsonSchema)]
    pub struct ApiErrorBody {
        pub code: String,
        pub message: String,
    }

    #[derive(JsonSchema)]
    pub struct TickEvent {
        pub seq: u64,
    }

    #[derive(JsonSchema)]
    pub struct HelloRequest {
        pub name: String,
    }

    #[derive(JsonSchema)]
    pub struct HelloReply {
        pub message: String,
    }

    #[derive(JsonSchema)]
    pub enum Role {
        Admin,
        Member,
    }

    #[foundation_http::get(
        "/users/{id}",
        openapi = { tags = ["users"], summary = "Get user", response = User, error = ApiErrorBody },
        mcp = { name = "get_user", description = "Fetch one user" }
    )]
    pub async fn get_user(id: String) -> User {
        unimplemented!()
    }

    #[foundation_http::post(
        "/users",
        openapi = { tags = ["users"], summary = "Create user", request = CreateUserRequest, response = User }
    )]
    pub async fn create_user(body: CreateUserRequest) -> User {
        unimplemented!()
    }

    #[foundation_http::get("/events", openapi = { tags = ["events"], sse = true, response = TickEvent })]
    pub async fn stream_events() -> Sse<TickEvent> {
        unimplemented!()
    }

    #[foundation_connectrpc::service(package = "acme.greeter.v1", name = "Greeter")]
    pub trait Greeter {
        #[mcp_tool(name = "say_hello", description = "Greet a caller")]
        async fn say_hello(&self, req: HelloRequest) -> HelloReply;

        #[server_stream]
        async fn watch_greetings(&self, req: HelloRequest) -> ServerStream<HelloReply>;

        #[bidi_stream]
        async fn chat(&self, req: BidiStream<HelloRequest, HelloReply>) -> BidiStream<HelloRequest, HelloReply>;
    }

    #[foundation_mcp::tool(name = "ping_tool", description = "Ping the service")]
    pub async fn ping_tool(req: HelloRequest) -> HelloReply {
        unimplemented!()
    }
"#;
