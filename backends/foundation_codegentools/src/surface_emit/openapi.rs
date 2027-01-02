//! OpenAPI 3.1 and 3.2 JSON emitter from [`ServiceSurfaceIr`].

use std::collections::BTreeSet;

use foundation_codegen::{
    ConnectStreamKind, HttpRouteSpec, McpToolSourceKind, SchemaKind, SchemaSpec, SchemaType,
    ServiceSurfaceIr,
};
use serde_json::{json, Map, Value};

use super::{validate_ir, SurfaceEmitError};

/// Target OpenAPI specification version.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenApiVersion {
    /// OpenAPI 3.1.0.
    V3_1,
    /// OpenAPI 3.2.0.
    V3_2,
}

impl OpenApiVersion {
    /// Return the semantic version string placed in the `openapi` field.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::V3_1 => "3.1.0",
            Self::V3_2 => "3.2.0",
        }
    }
}

/// Metadata placed in the OpenAPI `info` and `servers` objects.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenApiInfo {
    /// API title.
    pub title: String,
    /// API version string.
    pub version: String,
    /// Optional API description.
    pub description: Option<String>,
    /// Optional base server URL.
    pub server_url: Option<String>,
}

impl OpenApiInfo {
    /// Create OpenAPI metadata with a required title and version.
    #[must_use]
    pub fn new(title: impl Into<String>, version: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            version: version.into(),
            description: None,
            server_url: None,
        }
    }

    /// Attach a human-readable API description.
    #[must_use]
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Attach a primary server URL.
    #[must_use]
    pub fn with_server_url(mut self, server_url: impl Into<String>) -> Self {
        self.server_url = Some(server_url.into());
        self
    }
}

/// Emit an OpenAPI 3.1 or 3.2 JSON document from a validated [`ServiceSurfaceIr`].
///
/// # Errors
/// Returns [`SurfaceEmitError::InvalidIr`] if `ir.validate()` fails.
pub fn emit_openapi(
    ir: &ServiceSurfaceIr,
    version: OpenApiVersion,
    info: &OpenApiInfo,
) -> Result<Value, SurfaceEmitError> {
    validate_ir(ir)?;

    let mut paths = Map::new();
    let mut tags = BTreeSet::new();

    for route in &ir.http_routes {
        for tag in &route.tags {
            tags.insert(tag.clone());
        }
        let path_item = paths
            .entry(route.path.clone())
            .or_insert_with(|| Value::Object(Map::new()));
        if let Value::Object(path_obj) = path_item {
            let method_key = route.method.to_ascii_lowercase();
            path_obj.insert(method_key, build_http_operation(route, version));
        }
    }

    for service in &ir.connect_services {
        tags.insert(service.name.clone());
        for method in &service.methods {
            let mut op = Map::new();
            op.insert(
                "operationId".to_string(),
                Value::String(method.operation_id.clone()),
            );
            op.insert("tags".to_string(), json!([service.name]));
            if let Some(desc) = &method.description {
                op.insert("description".to_string(), Value::String(desc.clone()));
            }
            op.insert(
                "requestBody".to_string(),
                json!({
                    "required": true,
                    "content": {
                        "application/json": {
                            "schema": schema_ref_or_inline(&method.request_type)
                        }
                    }
                }),
            );

            let response_content = if method.stream_kind == ConnectStreamKind::Unary {
                json!({
                    "application/json": {
                        "schema": schema_ref_or_inline(&method.response_type)
                    }
                })
            } else if version == OpenApiVersion::V3_2 {
                json!({
                    "application/connect+json": {
                        "itemSchema": schema_ref_or_inline(&method.response_type)
                    }
                })
            } else {
                json!({
                    "application/connect+json": {
                        "schema": {
                            "type": "array",
                            "items": schema_ref_or_inline(&method.response_type)
                        }
                    }
                })
            };

            op.insert(
                "responses".to_string(),
                json!({
                    "200": {
                        "description": "ConnectRPC response",
                        "content": response_content
                    }
                }),
            );
            op.insert("x-connect-protocol".to_string(), Value::Bool(true));
            op.insert(
                "x-connect-stream".to_string(),
                Value::String(method.stream_kind.as_str().to_string()),
            );
            if method.idempotent {
                op.insert("x-connect-idempotent".to_string(), Value::Bool(true));
            }
            if let Some(mcp) = &method.mcp_tool {
                op.insert(
                    "x-mcp-tool".to_string(),
                    json!({
                        "name": mcp.name,
                        "description": mcp.description,
                    }),
                );
            }

            let path_item = paths
                .entry(method.procedure_path.clone())
                .or_insert_with(|| Value::Object(Map::new()));
            if let Value::Object(path_obj) = path_item {
                path_obj.insert("post".to_string(), Value::Object(op));
            }
        }
    }

    let mut schemas = Map::new();
    for (name, spec) in &ir.schemas {
        schemas.insert(name.clone(), emit_schema_spec(spec));
    }

    let mut info_obj = Map::new();
    info_obj.insert("title".to_string(), Value::String(info.title.clone()));
    info_obj.insert("version".to_string(), Value::String(info.version.clone()));
    if let Some(desc) = &info.description {
        info_obj.insert("description".to_string(), Value::String(desc.clone()));
    }

    let mut root = Map::new();
    root.insert(
        "openapi".to_string(),
        Value::String(version.as_str().to_string()),
    );
    root.insert("info".to_string(), Value::Object(info_obj));
    if let Some(url) = &info.server_url {
        root.insert("servers".to_string(), json!([{ "url": url }]));
    }
    if !tags.is_empty() {
        let tag_entries: Vec<Value> = tags.into_iter().map(|t| json!({ "name": t })).collect();
        root.insert("tags".to_string(), Value::Array(tag_entries));
    }
    root.insert("paths".to_string(), Value::Object(paths));
    root.insert(
        "components".to_string(),
        json!({ "schemas": Value::Object(schemas) }),
    );

    if !ir.mcp_tools.is_empty() {
        let mcp_entries: Vec<Value> = ir
            .mcp_tools
            .iter()
            .map(|tool| {
                let source = match &tool.source_kind {
                    McpToolSourceKind::Standalone => json!({ "kind": "standalone" }),
                    McpToolSourceKind::HttpRoute { method, path } => {
                        json!({ "kind": "http", "method": method, "path": path })
                    }
                    McpToolSourceKind::ConnectMethod { procedure_path } => {
                        json!({ "kind": "connect", "procedure": procedure_path })
                    }
                };
                json!({
                    "name": tool.name,
                    "description": tool.description,
                    "inputSchema": tool.input_schema.as_deref().map(schema_ref_or_inline),
                    "outputSchema": tool.output_schema.as_deref().map(schema_ref_or_inline),
                    "source": source,
                })
            })
            .collect();
        root.insert("x-mcp-tools".to_string(), Value::Array(mcp_entries));
    }

    Ok(Value::Object(root))
}

fn build_http_operation(route: &HttpRouteSpec, version: OpenApiVersion) -> Value {
    let mut op = Map::new();
    op.insert(
        "operationId".to_string(),
        Value::String(route.operation_id.clone()),
    );
    if let Some(summary) = &route.summary {
        op.insert("summary".to_string(), Value::String(summary.clone()));
    }
    if let Some(description) = &route.description {
        op.insert("description".to_string(), Value::String(description.clone()));
    }
    if !route.tags.is_empty() {
        op.insert("tags".to_string(), json!(route.tags));
    }

    let mut parameters = Vec::new();
    for param in &route.path_params {
        parameters.push(json!({
            "name": param.name,
            "in": "path",
            "required": true,
            "schema": { "type": param.ty }
        }));
    }
    for query in &route.query_params {
        parameters.push(json!({
            "name": query.name,
            "in": "query",
            "required": query.required,
            "schema": schema_ref_or_inline(&query.ty)
        }));
    }
    if !parameters.is_empty() {
        op.insert("parameters".to_string(), Value::Array(parameters));
    }

    if let Some(req_schema) = &route.request_schema {
        op.insert(
            "requestBody".to_string(),
            json!({
                "required": true,
                "content": {
                    "application/json": {
                        "schema": schema_ref_or_inline(req_schema)
                    }
                }
            }),
        );
    }

    let mut responses = Map::new();
    let ok_response = if route.sse {
        let item = route
            .response_schema
            .as_deref()
            .map_or_else(|| json!({ "type": "string" }), schema_ref_or_inline);
        if version == OpenApiVersion::V3_2 {
            json!({
                "description": "Server-Sent Events stream",
                "content": {
                    "text/event-stream": {
                        "itemSchema": item
                    }
                }
            })
        } else {
            json!({
                "description": "Server-Sent Events stream",
                "content": {
                    "text/event-stream": {
                        "schema": item
                    }
                }
            })
        }
    } else if let Some(res_schema) = &route.response_schema {
        json!({
            "description": "Success",
            "content": {
                "application/json": {
                    "schema": schema_ref_or_inline(res_schema)
                }
            }
        })
    } else {
        json!({ "description": "Success" })
    };
    responses.insert("200".to_string(), ok_response);

    if let Some(err_schema) = &route.error_schema {
        responses.insert(
            "default".to_string(),
            json!({
                "description": "Error response",
                "content": {
                    "application/json": {
                        "schema": schema_ref_or_inline(err_schema)
                    }
                }
            }),
        );
    }
    op.insert("responses".to_string(), Value::Object(responses));

    if let Some(mcp) = &route.mcp {
        op.insert(
            "x-mcp-tool".to_string(),
            json!({
                "name": mcp.name,
                "description": mcp.description,
            }),
        );
    }

    Value::Object(op)
}

fn emit_schema_spec(spec: &SchemaSpec) -> Value {
    let mut obj = Map::new();
    if let Some(desc) = &spec.description {
        obj.insert("description".to_string(), Value::String(desc.clone()));
    }
    match &spec.kind {
        SchemaKind::Struct { fields } => {
            obj.insert("type".to_string(), Value::String("object".to_string()));
            let mut props = Map::new();
            let mut required = Vec::new();
            for field in fields {
                let mut field_schema = emit_schema_type(&field.ty);
                if let (Some(desc), Value::Object(map)) = (&field.description, &mut field_schema) {
                    map.insert("description".to_string(), Value::String(desc.clone()));
                }
                props.insert(field.name.clone(), field_schema);
                if field.required {
                    required.push(Value::String(field.name.clone()));
                }
            }
            obj.insert("properties".to_string(), Value::Object(props));
            if !required.is_empty() {
                obj.insert("required".to_string(), Value::Array(required));
            }
        }
        SchemaKind::Enum { variants } => {
            let all_unit = variants.iter().all(|v| v.fields.is_empty());
            if all_unit {
                obj.insert("type".to_string(), Value::String("string".to_string()));
                let values: Vec<Value> = variants
                    .iter()
                    .map(|v| Value::String(v.name.clone()))
                    .collect();
                obj.insert("enum".to_string(), Value::Array(values));
            } else {
                let branches: Vec<Value> = variants
                    .iter()
                    .map(|variant| {
                        if variant.fields.is_empty() {
                            json!({ "type": "string", "const": variant.name })
                        } else {
                            let mut props = Map::new();
                            let mut req = Vec::new();
                            for f in &variant.fields {
                                props.insert(f.name.clone(), emit_schema_type(&f.ty));
                                if f.required {
                                    req.push(Value::String(f.name.clone()));
                                }
                            }
                            json!({
                                "type": "object",
                                "properties": {
                                    variant.name.clone(): {
                                        "type": "object",
                                        "properties": props,
                                        "required": req
                                    }
                                },
                                "required": [variant.name]
                            })
                        }
                    })
                    .collect();
                obj.insert("oneOf".to_string(), Value::Array(branches));
            }
        }
    }
    Value::Object(obj)
}

fn emit_schema_type(ty: &SchemaType) -> Value {
    match ty {
        SchemaType::String => json!({ "type": "string" }),
        SchemaType::Integer => json!({ "type": "integer" }),
        SchemaType::Number => json!({ "type": "number" }),
        SchemaType::Boolean => json!({ "type": "boolean" }),
        SchemaType::Array(inner) => json!({
            "type": "array",
            "items": emit_schema_type(inner)
        }),
        SchemaType::Map(inner) => json!({
            "type": "object",
            "additionalProperties": emit_schema_type(inner)
        }),
        SchemaType::Ref(name) => json!({ "$ref": format!("#/components/schemas/{name}") }),
        SchemaType::Any => json!({}),
        SchemaType::Null => json!({ "type": "null" }),
    }
}

fn schema_ref_or_inline(name: &str) -> Value {
    match name {
        "String" | "str" | "string" => json!({ "type": "string" }),
        "i8" | "i16" | "i32" | "i64" | "u8" | "u16" | "u32" | "u64" | "isize" | "usize"
        | "integer" => json!({ "type": "integer" }),
        "f32" | "f64" | "number" => json!({ "type": "number" }),
        "bool" | "boolean" => json!({ "type": "boolean" }),
        "()" => json!({ "type": "null" }),
        "Value" | "serde_json::Value" => json!({}),
        other => json!({ "$ref": format!("#/components/schemas/{other}") }),
    }
}
