//! Production example for `foundation_mcp`:
//! - Real `#[foundation_mcp::tool(...)]` definitions backed by `ConstSchema`
//! - `McpServiceScope` configured with `McpScopeConfig`
//! - Real JavaScript Object Notation Remote Procedure Call (JSON-RPC) 2.0
//!   `initialize`, `tools/list`, `tools/call`, and batch dispatch using `Ctx::host()`.
//!
//! Run with:
//! `cargo run -p foundation_mcp --example mcp_tool_server`

use std::collections::BTreeMap;
use std::sync::Arc;

use foundation_context::Ctx;
use foundation_errstacks::ErrorTrace;
use foundation_jsonschema::{ConstProperty, ConstSchema, Validatable};
use foundation_mcp::{
    BoxFuture, McpError, McpResult, McpScopeConfig, McpServiceScope, McpTool, McpToolMeta,
    McpToolOutput,
};
use futures_lite::future::block_on;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// Shared catalog state stored inside `Ctx` for tool handlers.
#[derive(Debug)]
struct ServiceCatalog {
    services: BTreeMap<String, ServiceRecord>,
}

/// Service inventory entry returned by Model Context Protocol (MCP) tools.
#[derive(Debug, Clone, Serialize)]
struct ServiceRecord {
    name: String,
    owner: String,
    replicas: u32,
    healthy: bool,
}

impl ServiceCatalog {
    fn production_defaults() -> Self {
        let mut services = BTreeMap::new();
        services.insert(
            "payments-api".to_string(),
            ServiceRecord {
                name: "payments-api".to_string(),
                owner: "platform-payments".to_string(),
                replicas: 6,
                healthy: true,
            },
        );
        services.insert(
            "search-indexer".to_string(),
            ServiceRecord {
                name: "search-indexer".to_string(),
                owner: "platform-search".to_string(),
                replicas: 3,
                healthy: true,
            },
        );
        Self { services }
    }
}

/// Typed arguments for `catalog.get_service`.
#[derive(Debug, Deserialize)]
struct GetServiceArgs {
    service_name: String,
}

static SERVICE_NAME_SCHEMA: ConstSchema = ConstSchema::string()
    .with_min_length(1)
    .with_max_length(64)
    .with_description("Registered service identifier.");
static GET_SERVICE_PROPS: [ConstProperty; 1] =
    [ConstProperty::new("service_name", &SERVICE_NAME_SCHEMA)
        .with_description("Name of the service to inspect.")];

impl Validatable for GetServiceArgs {
    const SCHEMA: ConstSchema = ConstSchema::object()
        .with_title("GetServiceArgs")
        .with_properties(&GET_SERVICE_PROPS)
        .with_required(&["service_name"])
        .with_additional_properties_allowed(false);
}

#[foundation_mcp::tool(
    name = "catalog.get_service",
    version = "1.0.0",
    description = "Returns deployment metadata for one named service.",
    schema = GetServiceArgs::SCHEMA
)]
fn get_service(ctx: Ctx, args: GetServiceArgs) -> McpResult<McpToolOutput> {
    let GetServiceArgs { service_name } = args;
    let output = {
        let catalog = ctx.get::<ServiceCatalog>().ok_or_else(|| {
            ErrorTrace::new(McpError::ToolExecution {
                tool: "catalog.get_service".to_string(),
                message: "ServiceCatalog missing from Ctx".to_string(),
            })
        })?;

        let Some(record) = catalog.services.get(&service_name) else {
            return Err(ErrorTrace::new(McpError::ToolExecution {
                tool: "catalog.get_service".to_string(),
                message: format!("service '{service_name}' was not found"),
            }));
        };

        tracing::info!(
            service = record.name.as_str(),
            replicas = record.replicas,
            "resolved service catalog entry"
        );

        McpToolOutput::text(format!(
            "{} (owner: {}, replicas: {}, healthy: {})",
            record.name, record.owner, record.replicas, record.healthy
        ))
        .with_structured(serde_json::to_value(record).map_err(|err| {
            ErrorTrace::new(McpError::Serialization {
                message: err.to_string(),
            })
        })?)
    };
    drop(ctx);
    Ok(output)
}

/// Typed arguments for `catalog.capacity_summary`.
#[derive(Debug, Clone, Copy, Deserialize)]
struct CapacitySummaryArgs {
    #[serde(default)]
    only_healthy: bool,
}

static ONLY_HEALTHY_SCHEMA: ConstSchema =
    ConstSchema::boolean().with_description("When true, include only healthy services.");
static CAPACITY_PROPS: [ConstProperty; 1] =
    [ConstProperty::new("only_healthy", &ONLY_HEALTHY_SCHEMA)];

impl Validatable for CapacitySummaryArgs {
    const SCHEMA: ConstSchema = ConstSchema::object()
        .with_title("CapacitySummaryArgs")
        .with_properties(&CAPACITY_PROPS)
        .with_additional_properties_allowed(false);
}

#[foundation_mcp::tool(
    name = "catalog.capacity_summary",
    version = "1.0.0",
    description = "Calculates total replica count across registered services.",
    schema = CapacitySummaryArgs::SCHEMA
)]
fn capacity_summary(ctx: Ctx, args: CapacitySummaryArgs) -> McpResult<McpToolOutput> {
    let output = {
        let catalog = ctx.get::<ServiceCatalog>().ok_or_else(|| {
            ErrorTrace::new(McpError::ToolExecution {
                tool: "catalog.capacity_summary".to_string(),
                message: "ServiceCatalog missing from Ctx".to_string(),
            })
        })?;

        let matched: Vec<&ServiceRecord> = catalog
            .services
            .values()
            .filter(|svc| !args.only_healthy || svc.healthy)
            .collect();
        let total_replicas: u32 = matched.iter().map(|svc| svc.replicas).sum();

        McpToolOutput::text(format!(
            "{} service(s), {} total replicas",
            matched.len(),
            total_replicas
        ))
        .with_structured(json!({
            "service_count": matched.len(),
            "total_replicas": total_replicas,
            "only_healthy": args.only_healthy,
        }))
    };
    drop(ctx);
    Ok(output)
}

async fn send_jsonrpc(
    scope: &McpServiceScope,
    ctx: &Ctx,
    payload: &Value,
) -> Result<Option<Value>, Box<dyn std::error::Error>> {
    let bytes = serde_json::to_vec(payload)?;
    let response = scope.handle_jsonrpc(ctx.fork(), &bytes).await?;
    match response {
        Some(raw) => Ok(Some(serde_json::from_slice(&raw)?)),
        None => Ok(None),
    }
}

fn build_demo_scope() -> McpResult<McpServiceScope> {
    let config = McpScopeConfig::new("ewe-ops-mcp", "1.0.0")
        .with_max_batch_size(32)
        .with_max_body_bytes(262_144);

    let mut scope = McpServiceScope::new(config);
    scope.register_tool(Arc::new(get_service))?;
    scope.register_tool(Arc::new(capacity_summary))?;
    Ok(scope)
}

async fn run_discovery_requests(
    scope: &McpServiceScope,
    ctx: &Ctx,
) -> Result<(), Box<dyn std::error::Error>> {
    // 1. JSON-RPC 2.0 initialize handshake.
    let init_resp = send_jsonrpc(
        scope,
        ctx,
        &json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {
                "protocolVersion": "2025-03-26",
                "capabilities": {},
                "clientInfo": { "name": "ops-cli", "version": "1.0.0" }
            }
        }),
    )
    .await?
    .ok_or("initialize must return a response")?;
    println!(
        "initialize -> {}",
        serde_json::to_string_pretty(&init_resp)?
    );

    // 2. Notification produces no response.
    let note_resp = send_jsonrpc(
        scope,
        ctx,
        &json!({
            "jsonrpc": "2.0",
            "method": "notifications/initialized"
        }),
    )
    .await?;
    assert!(note_resp.is_none());

    // 3. List registered tools and their Draft 2020-12 schemas.
    let list_resp = send_jsonrpc(
        scope,
        ctx,
        &json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/list"
        }),
    )
    .await?
    .ok_or("tools/list must return a response")?;
    println!(
        "\ntools/list -> {}",
        serde_json::to_string_pretty(&list_resp)?
    );

    Ok(())
}

async fn run_tool_requests(
    scope: &McpServiceScope,
    ctx: &Ctx,
) -> Result<(), Box<dyn std::error::Error>> {
    // 4. Invoke a tool with valid arguments.
    let call_resp = send_jsonrpc(
        scope,
        ctx,
        &json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/call",
            "params": {
                "name": "catalog.get_service",
                "arguments": { "service_name": "payments-api" }
            }
        }),
    )
    .await?
    .ok_or("tools/call must return a response")?;
    println!(
        "\ntools/call -> {}",
        serde_json::to_string_pretty(&call_resp)?
    );

    // 5. Batch request containing a ping, notification, valid tool call, and invalid call.
    let batch_resp = send_jsonrpc(
        scope,
        ctx,
        &json!([
            { "jsonrpc": "2.0", "id": "b-1", "method": "ping" },
            { "jsonrpc": "2.0", "method": "notifications/initialized" },
            {
                "jsonrpc": "2.0",
                "id": "b-2",
                "method": "tools/call",
                "params": {
                    "name": "catalog.capacity_summary",
                    "arguments": { "only_healthy": true }
                }
            },
            {
                "jsonrpc": "2.0",
                "id": "b-3",
                "method": "tools/call",
                "params": {
                    "name": "catalog.get_service",
                    "arguments": { "service_name": "" }
                }
            }
        ]),
    )
    .await?
    .ok_or("batch must return responses")?;
    println!("\nbatch -> {}", serde_json::to_string_pretty(&batch_resp)?);

    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    block_on(async {
        let scope = build_demo_scope()?;
        let ctx = Ctx::host();
        ctx.store(ServiceCatalog::production_defaults());

        run_discovery_requests(&scope, &ctx).await?;
        run_tool_requests(&scope, &ctx).await?;

        Ok(())
    })
}
