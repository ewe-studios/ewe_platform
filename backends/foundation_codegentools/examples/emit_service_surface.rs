//! Production pipeline example for `foundation_codegentools::surface_emit`:
//! scans real Rust `foundation_http`, `foundation_connectrpc`, `foundation_mcp`,
//! and `JsonSchema` definitions with `foundation_codegen::scan_source`, then emits
//! OpenAPI 3.1, TypeScript, pure JavaScript with JSDoc, and Rust client modules.
//!
//! Run with:
//! `cargo run -p foundation_codegentools --example emit_service_surface`

use foundation_codegen::scan_source;
use foundation_codegentools::surface_emit::{
    emit_javascript_client, emit_openapi, emit_rust_client, emit_typescript_client,
    write_emitted_files, JsClientConfig, OpenApiInfo, OpenApiVersion, RustClientConfig,
    TsClientConfig,
};

/// Representative Rust service source defining HTTP, Server-Sent Events (SSE),
/// ConnectRPC, Model Context Protocol (MCP), and `JsonSchema` types.
const SERVICE_SOURCE: &str = r#"
    #[derive(JsonSchema)]
    /// Customer account profile returned by the billing service.
    pub struct Account {
        pub id: String,
        pub email: String,
        pub plan: PlanTier,
        pub display_name: Option<String>,
    }

    #[derive(JsonSchema)]
    pub enum PlanTier {
        Free,
        Pro,
        Enterprise,
    }

    #[derive(JsonSchema)]
    pub struct CreateAccountRequest {
        pub email: String,
        pub plan: PlanTier,
    }

    #[derive(JsonSchema)]
    pub struct ServiceError {
        pub code: String,
        pub message: String,
    }

    #[derive(JsonSchema)]
    pub struct BillingEvent {
        pub sequence: u64,
        pub summary: String,
    }

    #[derive(JsonSchema)]
    pub struct InvoiceRequest {
        pub account_id: String,
    }

    #[derive(JsonSchema)]
    pub struct InvoiceSummary {
        pub invoice_id: String,
        pub amount_cents: u64,
    }

    #[foundation_http::get(
        "/accounts/{id}",
        openapi = { tags = ["accounts"], summary = "Fetch account", response = Account, error = ServiceError },
        mcp = { name = "get_account", description = "Fetch one customer account by identifier" }
    )]
    pub async fn get_account(id: String) -> Account {
        unimplemented!()
    }

    #[foundation_http::post(
        "/accounts",
        openapi = { tags = ["accounts"], summary = "Create account", request = CreateAccountRequest, response = Account }
    )]
    pub async fn create_account(body: CreateAccountRequest) -> Account {
        unimplemented!()
    }

    #[foundation_http::get(
        "/billing/events",
        openapi = { tags = ["billing"], sse = true, response = BillingEvent }
    )]
    pub async fn stream_billing_events() -> Sse<BillingEvent> {
        unimplemented!()
    }

    #[foundation_connectrpc::service(package = "acme.billing.v1", name = "Billing")]
    pub trait Billing {
        #[mcp_tool(name = "get_latest_invoice", description = "Fetch the latest invoice for an account")]
        async fn get_latest_invoice(&self, req: InvoiceRequest) -> InvoiceSummary;

        #[server_stream]
        async fn watch_invoices(&self, req: InvoiceRequest) -> ServerStream<InvoiceSummary>;
    }

    #[foundation_mcp::tool(name = "billing_health", description = "Check billing service health")]
    pub async fn billing_health(req: InvoiceRequest) -> InvoiceSummary {
        unimplemented!()
    }
"#;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Scan real Rust service source into the validated ServiceSurfaceIr.
    let ir = scan_source(SERVICE_SOURCE)?;
    ir.validate()?;

    println!(
        "Scanned ServiceSurfaceIr: {} HTTP route(s), {} ConnectRPC service(s), {} MCP tool(s), {} schema(s)",
        ir.http_routes.len(),
        ir.connect_services.len(),
        ir.mcp_tools.len(),
        ir.schemas.len()
    );

    // 2. Emit OpenAPI 3.1 specification.
    let info = OpenApiInfo::new("Acme Billing Surface", "1.0.0")
        .with_description("Unified HTTP, ConnectRPC, and MCP service contract.")
        .with_server_url("https://api.acme.example");
    let openapi_31 = emit_openapi(&ir, OpenApiVersion::V3_1, &info)?;
    assert_eq!(openapi_31["openapi"], "3.1.0");

    // 3. Emit TypeScript, pure JavaScript + JSDoc, and Rust clients.
    let ts_files = emit_typescript_client(&ir, &TsClientConfig::new("AcmeBillingClient"))?;
    let js_files = emit_javascript_client(&ir, &JsClientConfig::new("AcmeBillingClient"))?;
    let rust_files = emit_rust_client(&ir, &RustClientConfig::new("AcmeBillingClient"))?;

    // Verify every generated Rust module parses cleanly with `syn`.
    for (rel_path, source) in &rust_files {
        syn::parse_file(source)
            .map_err(|err| format!("generated Rust file '{rel_path}' failed to parse: {err}"))?;
    }

    // 4. Write all generated artifacts to a staging directory.
    let staging = tempfile::tempdir()?;
    let openapi_path = staging.path().join("openapi-3.1.json");
    std::fs::write(&openapi_path, serde_json::to_string_pretty(&openapi_31)?)?;
    let ts_count = write_emitted_files(&staging.path().join("ts"), &ts_files)?;
    let js_count = write_emitted_files(&staging.path().join("js"), &js_files)?;
    let rust_count = write_emitted_files(&staging.path().join("rust"), &rust_files)?;

    println!("Emitted OpenAPI 3.1 -> {}", openapi_path.display());
    println!(
        "Emitted TypeScript ({ts_count} files): {:?}",
        ts_files.keys().collect::<Vec<_>>()
    );
    println!(
        "Emitted JavaScript + JSDoc ({js_count} files): {:?}",
        js_files.keys().collect::<Vec<_>>()
    );
    println!(
        "Emitted Rust ({rust_count} files): {:?}",
        rust_files.keys().collect::<Vec<_>>()
    );

    Ok(())
}
