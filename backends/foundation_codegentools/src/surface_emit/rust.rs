//! Typed Rust client emitter from [`ServiceSurfaceIr`].

use std::collections::BTreeMap;
use std::fmt::Write as _;

use foundation_codegen::{
    HttpRouteSpec, SchemaKind, SchemaSpec, SchemaType, ServiceSurfaceIr,
};

use super::{to_snake_case, validate_ir, SurfaceEmitError};

/// Configuration for [`emit_rust_client`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RustClientConfig {
    /// Generated Rust client struct name.
    pub client_name: String,
    /// Whether to emit ConnectRPC methods alongside HTTP methods.
    pub include_connect: bool,
}

impl RustClientConfig {
    /// Create a Rust client configuration with a client struct name.
    #[must_use]
    pub fn new(client_name: impl Into<String>) -> Self {
        Self {
            client_name: client_name.into(),
            include_connect: true,
        }
    }

    /// Control whether ConnectRPC client methods are emitted.
    #[must_use]
    pub const fn with_connect(mut self, include_connect: bool) -> Self {
        self.include_connect = include_connect;
        self
    }
}

impl Default for RustClientConfig {
    fn default() -> Self {
        Self::new("ApiClient")
    }
}

/// Emit typed Rust client modules from a validated [`ServiceSurfaceIr`].
///
/// # Errors
/// Returns [`SurfaceEmitError::InvalidIr`] if `ir.validate()` fails.
pub fn emit_rust_client(
    ir: &ServiceSurfaceIr,
    config: &RustClientConfig,
) -> Result<BTreeMap<String, String>, SurfaceEmitError> {
    validate_ir(ir)?;

    let mut files = BTreeMap::new();
    files.insert("types.rs".to_string(), emit_types_rs(ir));
    files.insert("client.rs".to_string(), emit_client_rs(ir, config));
    files.insert(
        "mod.rs".to_string(),
        "//! Generated Rust API client.\n\npub mod client;\npub mod types;\n\npub use client::*;\npub use types::*;\n"
            .to_string(),
    );

    Ok(files)
}

fn emit_types_rs(ir: &ServiceSurfaceIr) -> String {
    let mut out = String::from(
        "//! Generated schema types.\n\nuse serde::{Deserialize, Serialize};\n\n",
    );
    for schema in ir.schemas.values() {
        write_rust_schema(&mut out, schema);
        out.push('\n');
    }
    out
}

fn write_rust_schema(out: &mut String, schema: &SchemaSpec) {
    if let Some(desc) = &schema.description {
        for line in desc.lines() {
            let _ = writeln!(out, "/// {line}");
        }
    }
    out.push_str("#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]\n");
    match &schema.kind {
        SchemaKind::Struct { fields } => {
            let _ = writeln!(out, "pub struct {} {{", schema.name);
            for field in fields {
                if let Some(desc) = &field.description {
                    for line in desc.lines() {
                        let _ = writeln!(out, "    /// {line}");
                    }
                }
                let rust_ident = sanitize_rust_ident(&field.rust_name);
                if field.name != rust_ident {
                    let _ = writeln!(out, "    #[serde(rename = \"{}\")]", field.name);
                }
                let base_ty = rust_type_for_schema(&field.ty);
                let field_ty = if field.required {
                    base_ty
                } else {
                    format!("Option<{base_ty}>")
                };
                let _ = writeln!(out, "    pub {rust_ident}: {field_ty},");
            }
            out.push_str("}\n");
        }
        SchemaKind::Enum { variants } => {
            let _ = writeln!(out, "pub enum {} {{", schema.name);
            for variant in variants {
                let ident = sanitize_rust_variant(&variant.name);
                if ident != variant.name {
                    let _ = writeln!(out, "    #[serde(rename = \"{}\")]", variant.name);
                }
                if variant.fields.is_empty() {
                    let _ = writeln!(out, "    {ident},");
                } else {
                    let _ = writeln!(out, "    {ident} {{");
                    for field in &variant.fields {
                        let rust_ident = sanitize_rust_ident(&field.rust_name);
                        let base_ty = rust_type_for_schema(&field.ty);
                        let field_ty = if field.required {
                            base_ty
                        } else {
                            format!("Option<{base_ty}>")
                        };
                        let _ = writeln!(out, "        {rust_ident}: {field_ty},");
                    }
                    out.push_str("    },\n");
                }
            }
            out.push_str("}\n");
        }
    }
}

fn emit_client_rs(ir: &ServiceSurfaceIr, config: &RustClientConfig) -> String {
    let mut out = String::from(
        "//! Generated typed Rust client built over `foundation_netio`.\n\n",
    );
    out.push_str("use std::future::Future;\n");
    out.push_str("use std::pin::Pin;\n");
    out.push_str("use std::sync::Arc;\n\n");
    out.push_str("use super::types::*;\n\n");

    out.push_str("/// Transport error returned by generated client methods.\n");
    out.push_str("#[derive(Debug)]\n");
    out.push_str("pub struct ClientCallError {\n");
    out.push_str("    pub status: u16,\n");
    out.push_str("    pub message: String,\n");
    out.push_str("}\n\n");

    out.push_str("/// Minimal async transport contract satisfied by `foundation_netio::shared::client::HttpClient`.\n");
    out.push_str("pub trait SurfaceTransport: Send + Sync + 'static {\n");
    out.push_str("    fn send_json(\n");
    out.push_str("        &self,\n");
    out.push_str("        method: &'static str,\n");
    out.push_str("        url: String,\n");
    out.push_str("        body: Option<Vec<u8>>,\n");
    out.push_str("    ) -> Pin<Box<dyn Future<Output = Result<(u16, Vec<u8>), ClientCallError>> + Send>>;\n");
    out.push_str("}\n\n");

    let _ = writeln!(out, "/// Typed client for this API surface.");
    let _ = writeln!(out, "pub struct {} {{", config.client_name);
    out.push_str("    base_url: String,\n");
    out.push_str("    transport: Arc<dyn SurfaceTransport>,\n");
    out.push_str("}\n\n");

    let _ = writeln!(out, "impl {} {{", config.client_name);
    out.push_str("    /// Create a new client targeting `base_url`.\n");
    out.push_str("    #[must_use]\n");
    out.push_str("    pub fn new(base_url: impl Into<String>, transport: Arc<dyn SurfaceTransport>) -> Self {\n");
    out.push_str("        Self {\n");
    out.push_str("            base_url: base_url.into().trim_end_matches('/').to_string(),\n");
    out.push_str("            transport,\n");
    out.push_str("        }\n");
    out.push_str("    }\n");

    for route in &ir.http_routes {
        out.push('\n');
        write_rust_http_method(&mut out, route);
    }

    if config.include_connect {
        for service in &ir.connect_services {
            for method in &service.methods {
                out.push('\n');
                let fn_name = sanitize_rust_ident(&to_snake_case(&method.name));
                let req_ty = rust_name_for_ref(&method.request_type);
                let res_ty = rust_name_for_ref(&method.response_type);
                let _ = writeln!(
                    out,
                    "    /// Call ConnectRPC procedure `{}`.",
                    method.procedure_path
                );
                let _ = writeln!(
                    out,
                    "    pub async fn {fn_name}(&self, request: &{req_ty}) -> Result<{res_ty}, ClientCallError> {{"
                );
                let _ = writeln!(
                    out,
                    "        let url = format!(\"{{}}{}\", self.base_url);",
                    method.procedure_path
                );
                out.push_str("        let payload = serde_json::to_vec(request).map_err(|e| ClientCallError { status: 0, message: e.to_string() })?;\n");
                out.push_str("        let (status, bytes) = self.transport.send_json(\"POST\", url, Some(payload)).await?;\n");
                out.push_str("        if !(200..300).contains(&status) {\n");
                out.push_str("            return Err(ClientCallError { status, message: String::from_utf8_lossy(&bytes).into_owned() });\n");
                out.push_str("        }\n");
                if res_ty == "()" {
                    out.push_str("        Ok(())\n");
                } else {
                    out.push_str("        serde_json::from_slice(&bytes).map_err(|e| ClientCallError { status, message: e.to_string() })\n");
                }
                out.push_str("    }\n");
            }
        }
    }

    out.push_str("}\n");
    out
}

fn write_rust_http_method(out: &mut String, route: &HttpRouteSpec) {
    let fn_name = sanitize_rust_ident(&to_snake_case(&route.operation_id));
    let mut params = vec!["&self".to_string()];
    for p in &route.path_params {
        let rust_param = sanitize_rust_ident(&p.name);
        let ty = match p.ty.as_str() {
            "integer" => "i64",
            "number" => "f64",
            "boolean" => "bool",
            _ => "&str",
        };
        params.push(format!("{rust_param}: {ty}"));
    }
    if let Some(req) = &route.request_schema {
        params.push(format!("body: &{}", rust_name_for_ref(req)));
    }
    let ret_ty = route
        .response_schema
        .as_deref()
        .map_or_else(|| "()".to_string(), rust_name_for_ref);

    if let Some(summary) = &route.summary {
        let _ = writeln!(out, "    /// {summary}");
    }
    let _ = writeln!(
        out,
        "    pub async fn {fn_name}({}) -> Result<{ret_ty}, ClientCallError> {{",
        params.join(", ")
    );

    let mut fmt_args = vec!["self.base_url".to_string()];
    let mut fmt_path = String::new();
    let mut rest = route.path.as_str();
    while let Some(open) = rest.find('{') {
        fmt_path.push_str(&rest[..open]);
        rest = &rest[open + 1..];
        if let Some(close) = rest.find('}') {
            let p = sanitize_rust_ident(&rest[..close]);
            fmt_path.push_str("{}");
            fmt_args.push(p);
            rest = &rest[close + 1..];
        } else {
            break;
        }
    }
    fmt_path.push_str(rest);
    let _ = writeln!(
        out,
        "        let url = format!(\"{{}}{fmt_path}\", {});",
        fmt_args.join(", ")
    );

    if route.request_schema.is_some() {
        out.push_str("        let payload = Some(serde_json::to_vec(body).map_err(|e| ClientCallError { status: 0, message: e.to_string() })?);\n");
    } else {
        out.push_str("        let payload = None;\n");
    }
    let _ = writeln!(
        out,
        "        let (status, bytes) = self.transport.send_json(\"{}\", url, payload).await?;",
        route.method
    );
    out.push_str("        if !(200..300).contains(&status) {\n");
    out.push_str("            return Err(ClientCallError { status, message: String::from_utf8_lossy(&bytes).into_owned() });\n");
    out.push_str("        }\n");
    if ret_ty == "()" {
        out.push_str("        Ok(())\n");
    } else {
        out.push_str("        serde_json::from_slice(&bytes).map_err(|e| ClientCallError { status, message: e.to_string() })\n");
    }
    out.push_str("    }\n");
}

fn rust_type_for_schema(ty: &SchemaType) -> String {
    match ty {
        SchemaType::String => "String".to_string(),
        SchemaType::Integer => "i64".to_string(),
        SchemaType::Number => "f64".to_string(),
        SchemaType::Boolean => "bool".to_string(),
        SchemaType::Array(inner) => format!("Vec<{}>", rust_type_for_schema(inner)),
        SchemaType::Map(inner) => {
            format!("std::collections::BTreeMap<String, {}>", rust_type_for_schema(inner))
        }
        SchemaType::Ref(name) => name.clone(),
        SchemaType::Any => "serde_json::Value".to_string(),
        SchemaType::Null => "()".to_string(),
    }
}

fn rust_name_for_ref(name: &str) -> String {
    match name {
        "str" | "string" => "String".to_string(),
        "integer" => "i64".to_string(),
        "number" => "f64".to_string(),
        "boolean" => "bool".to_string(),
        "Value" => "serde_json::Value".to_string(),
        other => other.to_string(),
    }
}

fn sanitize_rust_ident(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '_' { c } else { '_' })
        .collect();
    match cleaned.as_str() {
        "type" | "match" | "in" | "ref" | "mod" | "fn" | "struct" | "enum" | "impl" | "trait"
        | "async" | "await" | "self" | "Self" | "super" | "crate" | "move" | "loop" | "return" => {
            format!("r#{cleaned}")
        }
        "" => "field".to_string(),
        _ => cleaned,
    }
}

fn sanitize_rust_variant(raw: &str) -> String {
    let mut out = String::new();
    for part in raw.split(|c: char| !c.is_ascii_alphanumeric()) {
        if part.is_empty() {
            continue;
        }
        let mut chars = part.chars();
        if let Some(first) = chars.next() {
            out.push(first.to_ascii_uppercase());
            out.push_str(chars.as_str());
        }
    }
    if out.is_empty() {
        "Variant".to_string()
    } else {
        out
    }
}
