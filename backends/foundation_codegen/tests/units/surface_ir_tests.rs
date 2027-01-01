//! Unit tests for `foundation_codegen::surface_ir`.

use foundation_codegen::{
    scan_source, ConnectStreamKind, SchemaKind, SchemaType, SurfaceIrError,
};

#[test]
fn colon_path_params_normalize_to_braces_and_extract_types() {
    let source = r#"
        #[foundation_http::get("/orgs/:org_id/members/:member_id")]
        pub async fn get_member(org_id: String, member_id: u64) -> String {
            unimplemented!()
        }
    "#;
    let ir = scan_source(source).expect("scan source");
    assert_eq!(ir.http_routes.len(), 1);
    let route = &ir.http_routes[0];
    assert_eq!(route.path, "/orgs/{org_id}/members/{member_id}");
    assert_eq!(route.path_params.len(), 2);
    assert_eq!(route.path_params[0].name, "org_id");
    assert_eq!(route.path_params[0].ty, "string");
    assert_eq!(route.path_params[1].name, "member_id");
    assert_eq!(route.path_params[1].ty, "integer");
}

#[test]
fn serde_rename_all_and_skip_apply_to_struct_and_enum_schemas() {
    let source = r#"
        #[derive(JsonSchema)]
        #[serde(rename_all = "camelCase")]
        pub struct AccountRecord {
            pub account_id: String,
            pub display_name: Option<String>,
            #[serde(skip)]
            pub internal_secret: String,
            pub tags: Vec<String>,
            pub metadata: std::collections::BTreeMap<String, i64>,
        }

        #[derive(JsonSchema)]
        #[serde(rename_all = "snake_case")]
        pub enum AccountStatus {
            ActiveNow,
            Suspended,
        }
    "#;
    let ir = scan_source(source).expect("scan source");
    let account = ir.schemas.get("AccountRecord").expect("AccountRecord");
    let SchemaKind::Struct { fields } = &account.kind else {
        panic!("expected struct");
    };
    assert_eq!(fields.len(), 4);
    assert_eq!(fields[0].name, "accountId");
    assert!(fields[0].required);
    assert_eq!(fields[1].name, "displayName");
    assert!(!fields[1].required);
    assert_eq!(fields[2].ty, SchemaType::Array(Box::new(SchemaType::String)));
    assert_eq!(fields[3].ty, SchemaType::Map(Box::new(SchemaType::Integer)));

    let status = ir.schemas.get("AccountStatus").expect("AccountStatus");
    let SchemaKind::Enum { variants } = &status.kind else {
        panic!("expected enum");
    };
    assert_eq!(variants[0].name, "active_now");
    assert_eq!(variants[1].name, "suspended");
}

#[test]
fn connect_service_detects_all_stream_kinds_and_idempotency() {
    let source = r#"
        #[derive(JsonSchema)]
        pub struct Msg {
            pub body: String,
        }

        #[service("acme.chat.v1.Chat")]
        pub trait Chat {
            #[idempotent]
            async fn ping(&self, req: Msg) -> Msg;

            async fn subscribe(&self, req: Msg) -> ServerStream<Msg>;

            async fn upload(&self, req: ClientStream<Msg>) -> Msg;

            #[bidi_stream]
            async fn converse(&self, req: BidiStream<Msg, Msg>) -> BidiStream<Msg, Msg>;
        }
    "#;
    let ir = scan_source(source).expect("scan source");
    ir.validate().expect("valid IR");
    let svc = &ir.connect_services[0];
    assert_eq!(svc.package, "acme.chat.v1");
    assert_eq!(svc.name, "Chat");
    assert_eq!(svc.methods.len(), 4);
    assert_eq!(svc.methods[0].stream_kind, ConnectStreamKind::Unary);
    assert!(svc.methods[0].idempotent);
    assert_eq!(svc.methods[1].stream_kind, ConnectStreamKind::ServerStream);
    assert_eq!(svc.methods[2].stream_kind, ConnectStreamKind::ClientStream);
    assert_eq!(svc.methods[3].stream_kind, ConnectStreamKind::BidiStream);
}

#[test]
fn duplicate_http_route_and_duplicate_mcp_tool_fail_validation() {
    let dup_route = r#"
        #[foundation_http::get("/same")]
        pub async fn handler_one() {}

        #[foundation_http::get("/same")]
        pub async fn handler_two() {}
    "#;
    let ir = scan_source(dup_route).expect("scan");
    assert!(matches!(
        ir.validate(),
        Err(SurfaceIrError::DuplicateHttpRoute { .. })
    ));

    let dup_tool = r#"
        #[foundation_mcp::tool(name = "echo")]
        pub async fn echo_a() {}

        #[foundation_mcp::tool(name = "echo")]
        pub async fn echo_b() {}
    "#;
    let ir = scan_source(dup_tool).expect("scan");
    assert!(matches!(
        ir.validate(),
        Err(SurfaceIrError::DuplicateMcpTool { .. })
    ));
}

#[test]
fn invalid_rust_source_returns_parse_error() {
    let err = scan_source("pub fn broken( { }").expect_err("must fail");
    assert!(matches!(err, SurfaceIrError::ParseError { .. }));
}

#[test]
fn sse_return_type_sets_sse_flag() {
    let source = r#"
        #[derive(JsonSchema)]
        pub struct TickEvent {
            pub seq: u64,
        }

        #[foundation_http::get("/events")]
        pub async fn stream_events() -> Sse<TickEvent> {
            unimplemented!()
        }
    "#;
    let ir = scan_source(source).expect("scan");
    ir.validate().expect("valid");
    assert!(ir.http_routes[0].sse);
    assert_eq!(
        ir.http_routes[0].response_schema.as_deref(),
        Some("TickEvent")
    );
}
