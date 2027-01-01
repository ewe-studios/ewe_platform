//! Executable acceptance scenarios for `foundation_codegen::surface_ir`.

use tempfile::TempDir;

use foundation_codegen::{ConnectStreamKind, McpToolSourceKind, ServiceSurfaceIr, SurfaceIrError};

use crate::infra::{DirectSurfaceScanDriver, SurfaceScanProtocol};

/// Domain-specific language for service surface scanning scenarios.
pub struct SurfaceScanDsl<'a, P: SurfaceScanProtocol> {
    driver: &'a mut P,
    last_ir: Option<ServiceSurfaceIr>,
    last_error: Option<SurfaceIrError>,
}

impl<'a, P: SurfaceScanProtocol> SurfaceScanDsl<'a, P> {
    pub fn new(driver: &'a mut P) -> Self {
        Self {
            driver,
            last_ir: None,
            last_error: None,
        }
    }

    pub fn when_scanning_source(&mut self, source: &str) {
        match self.driver.scan_rust_source(source) {
            Ok(ir) => {
                self.last_ir = Some(ir);
                self.last_error = None;
            }
            Err(err) => {
                self.last_ir = None;
                self.last_error = Some(err);
            }
        }
    }

    pub fn when_scanning_workspace(&mut self, files: &[(&str, &str)]) {
        let temp = TempDir::new().expect("create temp workspace");
        for (rel, contents) in files {
            let path = temp.path().join(rel);
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).expect("create parent dir");
            }
            std::fs::write(&path, contents).expect("write source fixture");
        }
        match self.driver.scan_workspace_dir(temp.path()) {
            Ok(ir) => {
                self.last_ir = Some(ir);
                self.last_error = None;
            }
            Err(err) => {
                self.last_ir = None;
                self.last_error = Some(err);
            }
        }
    }

    pub fn when_validating_current_ir(&mut self) {
        let ir = self.last_ir.as_ref().expect("ir must exist before validation");
        self.last_error = self.driver.validate_ir(ir).err();
    }

    pub fn ir(&self) -> &ServiceSurfaceIr {
        self.last_ir.as_ref().expect("expected scanned IR")
    }

    pub fn then_validation_succeeds(&mut self) {
        self.when_validating_current_ir();
        assert!(
            self.last_error.is_none(),
            "expected valid IR, got error: {:?}",
            self.last_error
        );
    }

    pub fn then_validation_fails(&mut self) -> &SurfaceIrError {
        self.when_validating_current_ir();
        self.last_error
            .as_ref()
            .expect("expected validation error, got Ok")
    }
}

pub fn scenario_collects_http_connect_mcp_and_schemas_together() {
    let source = r#"
        #[derive(JsonSchema)]
        /// User profile returned by the API.
        pub struct User {
            /// Unique user identifier.
            pub id: String,
            pub email: String,
            pub nickname: Option<String>,
        }

        #[derive(JsonSchema)]
        pub struct CreateUserRequest {
            pub email: String,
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
        pub struct SearchInput {
            pub query: String,
        }

        /// Fetch one user by identifier.
        #[foundation_http::get(
            "/users/{id}",
            openapi = { tags = ["users"], summary = "Get user", response = User },
            mcp = { name = "get_user", description = "Fetch a user by id" }
        )]
        pub async fn get_user(id: String) -> User {
            unimplemented!()
        }

        /// Create a new user account.
        #[http_post(
            "/users",
            openapi = { tags = ["users"], request = CreateUserRequest, response = User }
        )]
        pub async fn create_user(body: CreateUserRequest) -> User {
            unimplemented!()
        }

        #[foundation_connectrpc::service(package = "acme.greeter.v1", name = "Greeter")]
        pub trait Greeter {
            /// Greet one caller.
            #[mcp_tool(name = "say_hello", description = "Greet a user by name")]
            async fn say_hello(&self, req: HelloRequest) -> HelloReply;

            /// Stream multiple greetings.
            #[server_stream]
            async fn watch_greetings(&self, req: HelloRequest) -> ServerStream<HelloReply>;
        }

        /// Search indexed documents.
        #[foundation_mcp::tool(name = "search_docs", description = "Search project docs")]
        pub async fn search_docs(input: SearchInput) -> User {
            unimplemented!()
        }
    "#;

    let mut driver = DirectSurfaceScanDriver;
    let mut dsl = SurfaceScanDsl::new(&mut driver);
    dsl.when_scanning_source(source);
    dsl.then_validation_succeeds();

    let ir = dsl.ir();
    assert_eq!(ir.http_routes.len(), 2);
    assert_eq!(ir.http_routes[0].method, "GET");
    assert_eq!(ir.http_routes[0].path, "/users/{id}");
    assert_eq!(ir.http_routes[0].path_params.len(), 1);
    assert_eq!(ir.http_routes[0].path_params[0].name, "id");
    assert_eq!(ir.http_routes[0].tags, vec!["users"]);
    assert_eq!(ir.http_routes[0].summary.as_deref(), Some("Get user"));
    assert_eq!(ir.http_routes[0].response_schema.as_deref(), Some("User"));

    assert_eq!(ir.http_routes[1].method, "POST");
    assert_eq!(ir.http_routes[1].path, "/users");
    assert_eq!(
        ir.http_routes[1].request_schema.as_deref(),
        Some("CreateUserRequest")
    );

    assert_eq!(ir.connect_services.len(), 1);
    let svc = &ir.connect_services[0];
    assert_eq!(svc.package, "acme.greeter.v1");
    assert_eq!(svc.name, "Greeter");
    assert_eq!(svc.methods.len(), 2);
    assert_eq!(svc.methods[0].procedure_path, "/acme.greeter.v1.Greeter/SayHello");
    assert_eq!(svc.methods[0].stream_kind, ConnectStreamKind::Unary);
    assert_eq!(
        svc.methods[1].procedure_path,
        "/acme.greeter.v1.Greeter/WatchGreetings"
    );
    assert_eq!(svc.methods[1].stream_kind, ConnectStreamKind::ServerStream);

    assert_eq!(ir.mcp_tools.len(), 3);
    assert!(ir.mcp_tools.iter().any(|t| {
        t.name == "get_user"
            && matches!(t.source_kind, McpToolSourceKind::HttpRoute { .. })
    }));
    assert!(ir.mcp_tools.iter().any(|t| {
        t.name == "say_hello"
            && matches!(t.source_kind, McpToolSourceKind::ConnectMethod { .. })
    }));
    assert!(ir.mcp_tools.iter().any(|t| {
        t.name == "search_docs"
            && matches!(t.source_kind, McpToolSourceKind::Standalone)
    }));

    assert!(ir.schemas.contains_key("User"));
    assert!(ir.schemas.contains_key("CreateUserRequest"));
    assert!(ir.schemas.contains_key("HelloRequest"));
    assert!(ir.schemas.contains_key("HelloReply"));
    assert!(ir.schemas.contains_key("SearchInput"));
}

pub fn scenario_workspace_scan_merges_multiple_files() {
    let mut driver = DirectSurfaceScanDriver;
    let mut dsl = SurfaceScanDsl::new(&mut driver);
    dsl.when_scanning_workspace(&[
        (
            "src/models.rs",
            r#"
            #[derive(JsonSchema)]
            pub struct Item {
                pub id: String,
                pub title: String,
            }
            "#,
        ),
        (
            "src/routes.rs",
            r#"
            #[foundation_http::get("/items/{id}", openapi = { response = Item })]
            pub async fn get_item(id: String) -> Item {
                unimplemented!()
            }
            "#,
        ),
    ]);
    dsl.then_validation_succeeds();

    let ir = dsl.ir();
    assert_eq!(ir.http_routes.len(), 1);
    assert!(ir.schemas.contains_key("Item"));
}

pub fn scenario_duplicate_operation_or_missing_schema_fails_validation() {
    let dup_source = r#"
        #[foundation_http::get("/ping", openapi = { operation_id = "ping" })]
        pub async fn ping_a() {}

        #[foundation_http::get("/health", openapi = { operation_id = "ping" })]
        pub async fn ping_b() {}
    "#;

    let mut driver = DirectSurfaceScanDriver;
    let mut dsl = SurfaceScanDsl::new(&mut driver);
    dsl.when_scanning_source(dup_source);
    let err = dsl.then_validation_fails();
    assert!(
        matches!(err, SurfaceIrError::DuplicateOperationId { .. }),
        "expected DuplicateOperationId, got {err:?}"
    );

    let missing_schema_source = r#"
        #[foundation_http::get("/orders/{id}", openapi = { response = UnknownOrder })]
        pub async fn get_order(id: String) -> UnknownOrder {
            unimplemented!()
        }
    "#;
    dsl.when_scanning_source(missing_schema_source);
    let err = dsl.then_validation_fails();
    assert!(
        matches!(err, SurfaceIrError::MissingSchemaRef { .. }),
        "expected MissingSchemaRef, got {err:?}"
    );
}
