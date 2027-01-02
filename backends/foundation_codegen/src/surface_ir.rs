//! Unified service surface intermediate representation (IR) and source scanner.
//!
//! Scans Rust source files with `syn` to extract Hypertext Transfer Protocol (HTTP)
//! routes, ConnectRPC services, Model Context Protocol (MCP) tools, and JSON
//! Schema types into one validated [`ServiceSurfaceIr`].

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use derive_more::{Display, Error};
use proc_macro2::TokenTree;
use serde::{Deserialize, Serialize};
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::visit::{self, Visit};
use syn::{
    Attribute, Expr, Fields, FnArg, GenericArgument, Ident, ItemEnum, ItemFn, ItemImpl, ItemStruct,
    ItemTrait, Lit, LitBool, LitStr, Meta, PathArguments, ReturnType, Signature, Token, TraitItem,
    TraitItemFn, Type,
};
use walkdir::WalkDir;

/// Error returned while scanning or validating a [`ServiceSurfaceIr`].
#[derive(Debug, Display, Error)]
pub enum SurfaceIrError {
    /// Failed to read a file or directory from disk.
    #[display("IO error at {}: {source}", path.display())]
    Io {
        /// File or directory path.
        path: PathBuf,
        /// Underlying input/output error.
        #[error(source)]
        source: std::io::Error,
    },

    /// Failed to parse a Rust source string or file.
    #[display("failed to parse Rust source{}: {message}", path.as_ref().map_or_else(String::new, |p| format!(" at {}", p.display())))]
    ParseError {
        /// Optional source file path.
        path: Option<PathBuf>,
        /// Parser error message.
        message: String,
    },

    /// Two operations share the same operation identifier.
    #[display("duplicate operation identifier: {operation_id}")]
    DuplicateOperationId {
        /// Conflicting operation identifier.
        operation_id: String,
    },

    /// Two HTTP routes declare the same method and normalized path.
    #[display("duplicate HTTP route: {method} {path}")]
    DuplicateHttpRoute {
        /// HTTP method.
        method: String,
        /// Normalized route path.
        path: String,
    },

    /// Two MCP tools share the same tool name.
    #[display("duplicate MCP tool name: {name}")]
    DuplicateMcpTool {
        /// Conflicting tool name.
        name: String,
    },

    /// An operation references a schema name that does not exist in `schemas`.
    #[display("operation `{operation_id}` references missing schema `{schema_name}`")]
    MissingSchemaRef {
        /// Operation that holds the broken reference.
        operation_id: String,
        /// Missing schema name.
        schema_name: String,
    },
}

/// Unified service surface extracted from one or more Rust source files.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ServiceSurfaceIr {
    /// Discovered HTTP routes.
    pub http_routes: Vec<HttpRouteSpec>,
    /// Discovered ConnectRPC service traits.
    pub connect_services: Vec<ConnectServiceSpec>,
    /// Discovered MCP tools (standalone, HTTP-bound, and ConnectRPC-bound).
    pub mcp_tools: Vec<McpToolSpec>,
    /// Discovered JSON Schema structs and enums keyed by type name.
    pub schemas: BTreeMap<String, SchemaSpec>,
}

impl ServiceSurfaceIr {
    /// Merge another [`ServiceSurfaceIr`] into this instance.
    pub fn merge(&mut self, other: Self) {
        self.http_routes.extend(other.http_routes);
        self.connect_services.extend(other.connect_services);
        self.mcp_tools.extend(other.mcp_tools);
        for (name, schema) in other.schemas {
            self.schemas.insert(name, schema);
        }
    }

    /// Validate uniqueness of operations, routes, tools, and schema references.
    ///
    /// # Errors
    /// Returns a [`SurfaceIrError`] when validation detects duplicates or missing schemas.
    pub fn validate(&self) -> std::result::Result<(), SurfaceIrError> {
        let mut operation_ids = BTreeSet::new();
        let mut http_keys = BTreeSet::new();

        for route in &self.http_routes {
            if !operation_ids.insert(route.operation_id.clone()) {
                return Err(SurfaceIrError::DuplicateOperationId {
                    operation_id: route.operation_id.clone(),
                });
            }
            let route_key = (route.method.clone(), route.path.clone());
            if !http_keys.insert(route_key) {
                return Err(SurfaceIrError::DuplicateHttpRoute {
                    method: route.method.clone(),
                    path: route.path.clone(),
                });
            }
            self.check_optional_schema_ref(&route.operation_id, route.request_schema.as_deref())?;
            self.check_optional_schema_ref(&route.operation_id, route.response_schema.as_deref())?;
            self.check_optional_schema_ref(&route.operation_id, route.error_schema.as_deref())?;
        }

        for service in &self.connect_services {
            for method in &service.methods {
                if !operation_ids.insert(method.operation_id.clone()) {
                    return Err(SurfaceIrError::DuplicateOperationId {
                        operation_id: method.operation_id.clone(),
                    });
                }
                self.check_optional_schema_ref(&method.operation_id, Some(&method.request_type))?;
                self.check_optional_schema_ref(&method.operation_id, Some(&method.response_type))?;
            }
        }

        let mut tool_names = BTreeSet::new();
        for tool in &self.mcp_tools {
            if !tool_names.insert(tool.name.clone()) {
                return Err(SurfaceIrError::DuplicateMcpTool {
                    name: tool.name.clone(),
                });
            }
            self.check_optional_schema_ref(&tool.name, tool.input_schema.as_deref())?;
            self.check_optional_schema_ref(&tool.name, tool.output_schema.as_deref())?;
        }

        Ok(())
    }

    fn check_optional_schema_ref(
        &self,
        operation_id: &str,
        schema_name: Option<&str>,
    ) -> std::result::Result<(), SurfaceIrError> {
        let Some(name) = schema_name else {
            return Ok(());
        };
        if name.is_empty() || is_builtin_type_name(name) || self.schemas.contains_key(name) {
            return Ok(());
        }
        Err(SurfaceIrError::MissingSchemaRef {
            operation_id: operation_id.to_string(),
            schema_name: name.to_string(),
        })
    }
}

/// Specification of one discovered HTTP route.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HttpRouteSpec {
    /// Unique operation identifier.
    pub operation_id: String,
    /// Uppercase HTTP method (for example `"GET"` or `"POST"`).
    pub method: String,
    /// Normalized route path using `{param}` placeholders.
    pub path: String,
    /// Extracted path parameters in declaration order.
    pub path_params: Vec<PathParamSpec>,
    /// Extracted query parameters.
    pub query_params: Vec<QueryParamSpec>,
    /// Optional request body schema name.
    pub request_schema: Option<String>,
    /// Optional response body schema name.
    pub response_schema: Option<String>,
    /// Optional error response schema name.
    pub error_schema: Option<String>,
    /// Short operation summary.
    pub summary: Option<String>,
    /// Detailed operation description from doc comments or metadata.
    pub description: Option<String>,
    /// OpenAPI tags assigned to this route.
    pub tags: Vec<String>,
    /// Whether this route streams Server-Sent Events (SSE).
    pub sse: bool,
    /// Optional MCP tool binding attached to this route.
    pub mcp: Option<McpBindingSpec>,
    /// Rust handler function name.
    pub handler_name: String,
    /// Optional source file path.
    pub source_file: Option<String>,
}

/// Path parameter extracted from an HTTP route pattern.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PathParamSpec {
    /// Parameter name.
    pub name: String,
    /// Parameter schema type name (for example `"string"` or `"integer"`).
    pub ty: String,
    /// Optional description.
    pub description: Option<String>,
}

/// Query parameter extracted from an HTTP route signature or metadata.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueryParamSpec {
    /// Parameter name.
    pub name: String,
    /// Parameter schema type name.
    pub ty: String,
    /// Whether the query parameter is required.
    pub required: bool,
    /// Optional description.
    pub description: Option<String>,
}

/// MCP binding metadata declared on an HTTP route or ConnectRPC method.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct McpBindingSpec {
    /// Exposed MCP tool name.
    pub name: String,
    /// Optional MCP tool description.
    pub description: Option<String>,
}

/// Streaming shape for a ConnectRPC method.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ConnectStreamKind {
    /// Single request and single response.
    Unary,
    /// Single request and streamed responses.
    ServerStream,
    /// Streamed requests and single response.
    ClientStream,
    /// Streamed requests and streamed responses.
    BidiStream,
}

impl ConnectStreamKind {
    /// Return the stable wire/extension string for this stream kind.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unary => "unary",
            Self::ServerStream => "server_stream",
            Self::ClientStream => "client_stream",
            Self::BidiStream => "bidi_stream",
        }
    }
}

/// Specification of one discovered ConnectRPC service trait.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConnectServiceSpec {
    /// Package namespace (for example `"acme.greeter.v1"`).
    pub package: String,
    /// Service name (for example `"Greeter"`).
    pub name: String,
    /// Optional service description.
    pub description: Option<String>,
    /// Methods belonging to this service.
    pub methods: Vec<ConnectMethodSpec>,
    /// Optional source file path.
    pub source_file: Option<String>,
}

/// Specification of one ConnectRPC procedure method.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConnectMethodSpec {
    /// Rust method name (for example `"say_hello"`).
    pub name: String,
    /// Wire RPC name (for example `"SayHello"`).
    pub rpc_name: String,
    /// Unique operation identifier across the surface.
    pub operation_id: String,
    /// Connect procedure path (for example `"/acme.greeter.v1.Greeter/SayHello"`).
    pub procedure_path: String,
    /// Request schema type name.
    pub request_type: String,
    /// Response schema type name.
    pub response_type: String,
    /// Streaming shape.
    pub stream_kind: ConnectStreamKind,
    /// Whether the procedure supports HTTP GET idempotent calls.
    pub idempotent: bool,
    /// Optional method description.
    pub description: Option<String>,
    /// Optional MCP tool binding.
    pub mcp_tool: Option<McpBindingSpec>,
}

/// Origin of an MCP tool entry.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum McpToolSourceKind {
    /// Declared via `#[foundation_mcp::tool(...)]` on a function.
    Standalone,
    /// Bound to an HTTP route via `mcp = { ... }`.
    HttpRoute {
        /// HTTP method.
        method: String,
        /// Normalized route path.
        path: String,
    },
    /// Bound to a ConnectRPC method via `#[mcp_tool(...)]`.
    ConnectMethod {
        /// Connect procedure path.
        procedure_path: String,
    },
}

/// Specification of one discovered MCP tool.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct McpToolSpec {
    /// Unique MCP tool name.
    pub name: String,
    /// Optional tool description.
    pub description: Option<String>,
    /// Optional input schema name.
    pub input_schema: Option<String>,
    /// Optional output schema name.
    pub output_schema: Option<String>,
    /// Origin of this tool definition.
    pub source_kind: McpToolSourceKind,
    /// Optional source file path.
    pub source_file: Option<String>,
}

/// JSON Schema specification extracted from a `#[derive(JsonSchema)]` type.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchemaSpec {
    /// Type name.
    pub name: String,
    /// Optional type description from doc comments.
    pub description: Option<String>,
    /// Struct or enum definition.
    pub kind: SchemaKind,
    /// Optional source file path.
    pub source_file: Option<String>,
}

/// Structural kind of a [`SchemaSpec`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SchemaKind {
    /// Product type with named fields.
    Struct {
        /// Struct fields in declaration order.
        fields: Vec<SchemaFieldSpec>,
    },
    /// Sum type with variants.
    Enum {
        /// Enum variants in declaration order.
        variants: Vec<SchemaVariantSpec>,
    },
}

/// Field inside a struct schema or struct enum variant.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchemaFieldSpec {
    /// Wire/JSON field name after serde rename rules.
    pub name: String,
    /// Original Rust identifier.
    pub rust_name: String,
    /// Field schema type.
    pub ty: SchemaType,
    /// Whether the field is required (false for `Option<T>`).
    pub required: bool,
    /// Optional field description.
    pub description: Option<String>,
}

/// Variant inside an enum schema.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchemaVariantSpec {
    /// Wire/JSON variant name after serde rename rules.
    pub name: String,
    /// Optional variant description.
    pub description: Option<String>,
    /// Optional fields for tuple or struct variants.
    pub fields: Vec<SchemaFieldSpec>,
}

/// Normalized schema type independent of Rust syntax.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SchemaType {
    /// UTF-8 string.
    String,
    /// Signed or unsigned integer.
    Integer,
    /// Floating-point number.
    Number,
    /// Boolean flag.
    Boolean,
    /// Homogeneous array.
    Array(Box<SchemaType>),
    /// String-keyed dictionary/map.
    Map(Box<SchemaType>),
    /// Reference to another named schema.
    Ref(String),
    /// Arbitrary JSON value.
    Any,
    /// Null or unit value.
    Null,
}

/// Scan an in-memory Rust source string into a [`ServiceSurfaceIr`].
///
/// # Errors
/// Returns [`SurfaceIrError::ParseError`] if `source` is not valid Rust syntax.
pub fn scan_source(source: &str) -> std::result::Result<ServiceSurfaceIr, SurfaceIrError> {
    scan_source_with_path(source, None)
}

/// Scan a single Rust source file from disk into a [`ServiceSurfaceIr`].
///
/// # Errors
/// Returns [`SurfaceIrError::Io`] or [`SurfaceIrError::ParseError`].
pub fn scan_file(path: &Path) -> std::result::Result<ServiceSurfaceIr, SurfaceIrError> {
    let source = std::fs::read_to_string(path).map_err(|source| SurfaceIrError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    scan_source_with_path(&source, Some(path))
}

/// Scan all `.rs` files under `root` into one merged [`ServiceSurfaceIr`].
///
/// Skips `target/` and hidden directories such as `.git/`.
///
/// # Errors
/// Returns [`SurfaceIrError::Io`] or [`SurfaceIrError::ParseError`].
pub fn scan_workspace(root: &Path) -> std::result::Result<ServiceSurfaceIr, SurfaceIrError> {
    if root.is_file() {
        return scan_file(root);
    }
    let mut files = Vec::new();
    for entry in WalkDir::new(root)
        .into_iter()
        .filter_entry(|e| !should_skip_entry(e.path(), root))
    {
        let entry = entry.map_err(|e| SurfaceIrError::Io {
            path: root.to_path_buf(),
            source: std::io::Error::other(e.to_string()),
        })?;
        if entry.file_type().is_file()
            && entry.path().extension().and_then(|s| s.to_str()) == Some("rs")
        {
            files.push(entry.into_path());
        }
    }
    files.sort();

    let mut merged = ServiceSurfaceIr::default();
    for file in files {
        let ir = scan_file(&file)?;
        merged.merge(ir);
    }
    Ok(merged)
}

fn should_skip_entry(path: &Path, root: &Path) -> bool {
    if path == root {
        return false;
    }
    let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
        return false;
    };
    name == "target" || name == "node_modules" || name.starts_with('.')
}

fn scan_source_with_path(
    source: &str,
    path: Option<&Path>,
) -> std::result::Result<ServiceSurfaceIr, SurfaceIrError> {
    let syntax = syn::parse_file(source).map_err(|err| SurfaceIrError::ParseError {
        path: path.map(Path::to_path_buf),
        message: err.to_string(),
    })?;
    let mut visitor = SurfaceVisitor {
        ir: ServiceSurfaceIr::default(),
        source_file: path.map(|p| p.display().to_string()),
    };
    visitor.visit_file(&syntax);
    Ok(visitor.ir)
}

struct SurfaceVisitor {
    ir: ServiceSurfaceIr,
    source_file: Option<String>,
}

impl<'ast> Visit<'ast> for SurfaceVisitor {
    fn visit_item_fn(&mut self, node: &'ast ItemFn) {
        self.inspect_function(&node.attrs, &node.sig);
        visit::visit_item_fn(self, node);
    }

    fn visit_item_impl(&mut self, node: &'ast ItemImpl) {
        for item in &node.items {
            if let syn::ImplItem::Fn(method) = item {
                self.inspect_function(&method.attrs, &method.sig);
            }
        }
        visit::visit_item_impl(self, node);
    }

    fn visit_item_trait(&mut self, node: &'ast ItemTrait) {
        if let Some(service) = self.extract_connect_service(node) {
            for method in &service.methods {
                if let Some(binding) = &method.mcp_tool {
                    self.ir.mcp_tools.push(McpToolSpec {
                        name: binding.name.clone(),
                        description: binding
                            .description
                            .clone()
                            .or_else(|| method.description.clone()),
                        input_schema: Some(method.request_type.clone()),
                        output_schema: Some(method.response_type.clone()),
                        source_kind: McpToolSourceKind::ConnectMethod {
                            procedure_path: method.procedure_path.clone(),
                        },
                        source_file: self.source_file.clone(),
                    });
                }
            }
            self.ir.connect_services.push(service);
        }
        visit::visit_item_trait(self, node);
    }

    fn visit_item_struct(&mut self, node: &'ast ItemStruct) {
        if has_json_schema_derive(&node.attrs) {
            let schema = self.extract_struct_schema(node);
            self.ir.schemas.insert(schema.name.clone(), schema);
        }
        visit::visit_item_struct(self, node);
    }

    fn visit_item_enum(&mut self, node: &'ast ItemEnum) {
        if has_json_schema_derive(&node.attrs) {
            let schema = self.extract_enum_schema(node);
            self.ir.schemas.insert(schema.name.clone(), schema);
        }
        visit::visit_item_enum(self, node);
    }
}

impl SurfaceVisitor {
    fn inspect_function(&mut self, attrs: &[Attribute], sig: &Signature) {
        let doc = extract_doc_comment(attrs);
        let mut matched_http = false;

        for attr in attrs {
            if let Some(method) = http_method_from_attr(attr) {
                matched_http = true;
                if let Some(route) = self.extract_http_route(attr, method, sig, doc.as_deref()) {
                    if let Some(binding) = &route.mcp {
                        self.ir.mcp_tools.push(McpToolSpec {
                            name: binding.name.clone(),
                            description: binding
                                .description
                                .clone()
                                .or_else(|| route.description.clone())
                                .or_else(|| route.summary.clone()),
                            input_schema: route.request_schema.clone(),
                            output_schema: route.response_schema.clone(),
                            source_kind: McpToolSourceKind::HttpRoute {
                                method: route.method.clone(),
                                path: route.path.clone(),
                            },
                            source_file: self.source_file.clone(),
                        });
                    }
                    self.ir.http_routes.push(route);
                }
            }
        }

        if !matched_http {
            for attr in attrs {
                if is_mcp_tool_attr(attr) {
                    let tool = self.extract_standalone_mcp_tool(attr, sig, doc.as_deref());
                    self.ir.mcp_tools.push(tool);
                }
            }
        }
    }

    fn extract_http_route(
        &self,
        attr: &Attribute,
        method: &str,
        sig: &Signature,
        doc: Option<&str>,
    ) -> Option<HttpRouteSpec> {
        let parsed = attr.parse_args::<HttpRouteAttrArgs>().ok()?;
        let normalized_path = normalize_route_path(&parsed.path);
        let path_param_names = extract_path_param_names(&normalized_path);
        let param_types = extract_fn_param_types(sig);

        let path_params = path_param_names
            .iter()
            .map(|name| {
                let ty = param_types
                    .get(name)
                    .map_or_else(|| "string".to_string(), |t| schema_type_param_label(t));
                PathParamSpec {
                    name: name.clone(),
                    ty,
                    description: None,
                }
            })
            .collect();

        let (inferred_req, inferred_query, inferred_res, inferred_err, inferred_sse) =
            infer_http_signature_schemas(sig, &path_param_names);

        let handler_name = sig.ident.to_string();
        let operation_id = parsed
            .openapi
            .operation_id
            .unwrap_or_else(|| handler_name.clone());
        let summary = parsed
            .openapi
            .summary
            .or_else(|| doc.and_then(|d| d.lines().next().map(str::to_string)));
        let description = parsed
            .openapi
            .description
            .or_else(|| doc.map(str::to_string));

        Some(HttpRouteSpec {
            operation_id,
            method: method.to_string(),
            path: normalized_path,
            path_params,
            query_params: inferred_query,
            request_schema: parsed.openapi.request.or(inferred_req),
            response_schema: parsed.openapi.response.or(inferred_res),
            error_schema: parsed.openapi.error.or(inferred_err),
            summary,
            description,
            tags: parsed.openapi.tags,
            sse: parsed.openapi.sse.unwrap_or(inferred_sse),
            mcp: parsed.mcp,
            handler_name,
            source_file: self.source_file.clone(),
        })
    }

    fn extract_connect_service(&self, node: &ItemTrait) -> Option<ConnectServiceSpec> {
        let attr = node.attrs.iter().find(|a| is_connect_service_attr(a))?;
        let args = attr
            .parse_args::<ConnectServiceAttrArgs>()
            .unwrap_or_default();
        let service_name = args.name.unwrap_or_else(|| node.ident.to_string());
        let package = args.package.unwrap_or_default();
        let description = extract_doc_comment(&node.attrs);

        let mut methods = Vec::new();
        for item in &node.items {
            if let TraitItem::Fn(method) = item {
                methods.push(self.extract_connect_method(method, &package, &service_name));
            }
        }

        Some(ConnectServiceSpec {
            package,
            name: service_name,
            description,
            methods,
            source_file: self.source_file.clone(),
        })
    }

    fn extract_connect_method(
        &self,
        method: &TraitItemFn,
        package: &str,
        service_name: &str,
    ) -> ConnectMethodSpec {
        let rust_name = method.sig.ident.to_string();
        let rpc_name = snake_to_pascal(&rust_name);
        let description = extract_doc_comment(&method.attrs);

        let mut stream_kind = infer_connect_stream_kind(&method.sig);
        let mut idempotent = false;
        let mut mcp_tool = None;

        for attr in &method.attrs {
            if attr_matches_last(attr, "server_stream") {
                stream_kind = ConnectStreamKind::ServerStream;
            } else if attr_matches_last(attr, "client_stream") {
                stream_kind = ConnectStreamKind::ClientStream;
            } else if attr_matches_last(attr, "bidi_stream") {
                stream_kind = ConnectStreamKind::BidiStream;
            } else if attr_matches_last(attr, "idempotent") {
                idempotent = true;
            } else if attr_matches_last(attr, "rpc") {
                if let Ok(rpc_args) = attr.parse_args::<ConnectRpcMethodArgs>() {
                    if let Some(kind) = rpc_args.stream_kind {
                        stream_kind = kind;
                    }
                    if let Some(idem) = rpc_args.idempotent {
                        idempotent = idem;
                    }
                }
            } else if is_mcp_tool_attr(attr) {
                let parsed = attr
                    .parse_args::<McpAttrArgs>()
                    .unwrap_or_default();
                mcp_tool = Some(McpBindingSpec {
                    name: parsed.name.unwrap_or_else(|| rust_name.clone()),
                    description: parsed.description.or_else(|| description.clone()),
                });
            }
        }

        let (request_type, response_type) = extract_connect_req_res(&method.sig);
        let qualified_service = if package.is_empty() {
            service_name.to_string()
        } else {
            format!("{package}.{service_name}")
        };
        let procedure_path = format!("/{qualified_service}/{rpc_name}");
        let operation_id = format!("{}_{}", pascal_to_snake(service_name), rust_name);

        ConnectMethodSpec {
            name: rust_name,
            rpc_name,
            operation_id,
            procedure_path,
            request_type,
            response_type,
            stream_kind,
            idempotent,
            description,
            mcp_tool,
        }
    }

    fn extract_standalone_mcp_tool(
        &self,
        attr: &Attribute,
        sig: &Signature,
        doc: Option<&str>,
    ) -> McpToolSpec {
        let parsed = attr.parse_args::<McpAttrArgs>().unwrap_or_default();
        let name = parsed.name.unwrap_or_else(|| sig.ident.to_string());
        let description = parsed.description.or_else(|| doc.map(str::to_string));

        let mut inferred_input = None;
        for arg in &sig.inputs {
            if let FnArg::Typed(pat_ty) = arg {
                let ty_name = unwrap_primary_type_name(&pat_ty.ty);
                if let Some(ty_name) = ty_name {
                    if !is_context_type_name(&ty_name) {
                        inferred_input = Some(ty_name);
                        break;
                    }
                }
            }
        }
        let inferred_output = extract_return_primary_type(&sig.output);

        McpToolSpec {
            name,
            description,
            input_schema: parsed.input.or(inferred_input),
            output_schema: parsed.output.or(inferred_output),
            source_kind: McpToolSourceKind::Standalone,
            source_file: self.source_file.clone(),
        }
    }

    fn extract_struct_schema(&self, node: &ItemStruct) -> SchemaSpec {
        let rename_all = extract_serde_rename_all(&node.attrs);
        let fields = match &node.fields {
            Fields::Named(named) => named
                .named
                .iter()
                .filter(|f| !has_serde_skip(&f.attrs))
                .map(|field| {
                    let rust_name = field
                        .ident
                        .as_ref()
                        .map_or_else(String::new, ToString::to_string);
                    let wire_name = extract_serde_rename(&field.attrs).unwrap_or_else(|| {
                        apply_rename_all(&rust_name, rename_all.as_deref())
                    });
                    let (ty, required) = rust_type_to_schema_type(&field.ty);
                    SchemaFieldSpec {
                        name: wire_name,
                        rust_name,
                        ty,
                        required,
                        description: extract_doc_comment(&field.attrs),
                    }
                })
                .collect(),
            Fields::Unnamed(unnamed) => unnamed
                .unnamed
                .iter()
                .enumerate()
                .map(|(idx, field)| {
                    let (ty, required) = rust_type_to_schema_type(&field.ty);
                    let name = format!("field_{idx}");
                    SchemaFieldSpec {
                        name: name.clone(),
                        rust_name: name,
                        ty,
                        required,
                        description: extract_doc_comment(&field.attrs),
                    }
                })
                .collect(),
            Fields::Unit => Vec::new(),
        };

        SchemaSpec {
            name: node.ident.to_string(),
            description: extract_doc_comment(&node.attrs),
            kind: SchemaKind::Struct { fields },
            source_file: self.source_file.clone(),
        }
    }

    fn extract_enum_schema(&self, node: &ItemEnum) -> SchemaSpec {
        let rename_all = extract_serde_rename_all(&node.attrs);
        let variants = node
            .variants
            .iter()
            .filter(|v| !has_serde_skip(&v.attrs))
            .map(|variant| {
                let raw_name = variant.ident.to_string();
                let wire_name = extract_serde_rename(&variant.attrs)
                    .unwrap_or_else(|| apply_rename_all(&raw_name, rename_all.as_deref()));
                let fields = match &variant.fields {
                    Fields::Named(named) => named
                        .named
                        .iter()
                        .filter(|f| !has_serde_skip(&f.attrs))
                        .map(|field| {
                            let rust_name = field
                                .ident
                                .as_ref()
                                .map_or_else(String::new, ToString::to_string);
                            let name = extract_serde_rename(&field.attrs)
                                .unwrap_or_else(|| rust_name.clone());
                            let (ty, required) = rust_type_to_schema_type(&field.ty);
                            SchemaFieldSpec {
                                name,
                                rust_name,
                                ty,
                                required,
                                description: extract_doc_comment(&field.attrs),
                            }
                        })
                        .collect(),
                    Fields::Unnamed(unnamed) => unnamed
                        .unnamed
                        .iter()
                        .enumerate()
                        .map(|(idx, field)| {
                            let (ty, required) = rust_type_to_schema_type(&field.ty);
                            let name = format!("value_{idx}");
                            SchemaFieldSpec {
                                name: name.clone(),
                                rust_name: name,
                                ty,
                                required,
                                description: extract_doc_comment(&field.attrs),
                            }
                        })
                        .collect(),
                    Fields::Unit => Vec::new(),
                };
                SchemaVariantSpec {
                    name: wire_name,
                    description: extract_doc_comment(&variant.attrs),
                    fields,
                }
            })
            .collect();

        SchemaSpec {
            name: node.ident.to_string(),
            description: extract_doc_comment(&node.attrs),
            kind: SchemaKind::Enum { variants },
            source_file: self.source_file.clone(),
        }
    }
}

// ---------------------------------------------------------------------------
// Attribute parsing helpers

#[derive(Default)]
struct OpenApiAttrArgs {
    operation_id: Option<String>,
    summary: Option<String>,
    description: Option<String>,
    tags: Vec<String>,
    request: Option<String>,
    response: Option<String>,
    error: Option<String>,
    sse: Option<bool>,
}

struct HttpRouteAttrArgs {
    path: String,
    openapi: OpenApiAttrArgs,
    mcp: Option<McpBindingSpec>,
}

impl Parse for HttpRouteAttrArgs {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let path_lit: LitStr = input.parse()?;
        let mut openapi = OpenApiAttrArgs::default();
        let mut mcp = None;

        while input.peek(Token![,]) {
            let _: Token![,] = input.parse()?;
            if input.is_empty() {
                break;
            }
            let key: Ident = input.parse()?;
            let _: Token![=] = input.parse()?;
            match key.to_string().as_str() {
                "openapi" => {
                    let content;
                    syn::braced!(content in input);
                    openapi = parse_openapi_block(&content)?;
                }
                "mcp" => {
                    let content;
                    syn::braced!(content in input);
                    let parsed = parse_mcp_block(&content)?;
                    mcp = Some(McpBindingSpec {
                        name: parsed.name.unwrap_or_default(),
                        description: parsed.description,
                    });
                }
                "tag" => {
                    let tag: LitStr = input.parse()?;
                    openapi.tags.push(tag.value());
                }
                "summary" => {
                    let s: LitStr = input.parse()?;
                    openapi.summary = Some(s.value());
                }
                "description" => {
                    let s: LitStr = input.parse()?;
                    openapi.description = Some(s.value());
                }
                "operation_id" => {
                    let s: LitStr = input.parse()?;
                    openapi.operation_id = Some(s.value());
                }
                _ => {
                    skip_attr_value(input)?;
                }
            }
        }

        Ok(Self {
            path: path_lit.value(),
            openapi,
            mcp,
        })
    }
}

fn parse_openapi_block(input: ParseStream<'_>) -> syn::Result<OpenApiAttrArgs> {
    let mut args = OpenApiAttrArgs::default();
    while !input.is_empty() {
        let key: Ident = input.parse()?;
        let _: Token![=] = input.parse()?;
        match key.to_string().as_str() {
            "operation_id" => {
                let s: LitStr = input.parse()?;
                args.operation_id = Some(s.value());
            }
            "summary" => {
                let s: LitStr = input.parse()?;
                args.summary = Some(s.value());
            }
            "description" => {
                let s: LitStr = input.parse()?;
                args.description = Some(s.value());
            }
            "tag" => {
                let s: LitStr = input.parse()?;
                args.tags.push(s.value());
            }
            "tags" => {
                let content;
                syn::bracketed!(content in input);
                let items: Punctuated<LitStr, Token![,]> =
                    content.parse_terminated(<LitStr as Parse>::parse, Token![,])?;
                args.tags.extend(items.into_iter().map(|s| s.value()));
            }
            "request" => {
                args.request = Some(parse_type_or_str(input)?);
            }
            "response" => {
                args.response = Some(parse_type_or_str(input)?);
            }
            "error" => {
                args.error = Some(parse_type_or_str(input)?);
            }
            "sse" => {
                let b: LitBool = input.parse()?;
                args.sse = Some(b.value());
            }
            _ => {
                skip_attr_value(input)?;
            }
        }
        if input.peek(Token![,]) {
            let _: Token![,] = input.parse()?;
        }
    }
    Ok(args)
}

#[derive(Default)]
struct McpAttrArgs {
    name: Option<String>,
    description: Option<String>,
    input: Option<String>,
    output: Option<String>,
}

impl Parse for McpAttrArgs {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        parse_mcp_block(input)
    }
}

fn parse_mcp_block(input: ParseStream<'_>) -> syn::Result<McpAttrArgs> {
    let mut args = McpAttrArgs::default();
    while !input.is_empty() {
        if input.peek(LitStr) && args.name.is_none() {
            let s: LitStr = input.parse()?;
            args.name = Some(s.value());
        } else {
            let key: Ident = input.parse()?;
            let _: Token![=] = input.parse()?;
            match key.to_string().as_str() {
                "name" => {
                    let s: LitStr = input.parse()?;
                    args.name = Some(s.value());
                }
                "description" => {
                    let s: LitStr = input.parse()?;
                    args.description = Some(s.value());
                }
                "input" => {
                    args.input = Some(parse_type_or_str(input)?);
                }
                "output" => {
                    args.output = Some(parse_type_or_str(input)?);
                }
                _ => {
                    skip_attr_value(input)?;
                }
            }
        }
        if input.peek(Token![,]) {
            let _: Token![,] = input.parse()?;
        }
    }
    Ok(args)
}

#[derive(Default)]
struct ConnectServiceAttrArgs {
    package: Option<String>,
    name: Option<String>,
}

impl Parse for ConnectServiceAttrArgs {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let mut args = Self::default();
        if input.peek(LitStr) {
            let full: LitStr = input.parse()?;
            let val = full.value();
            if let Some((pkg, name)) = val.rsplit_once('.') {
                args.package = Some(pkg.to_string());
                args.name = Some(name.to_string());
            } else {
                args.name = Some(val);
            }
            return Ok(args);
        }
        while !input.is_empty() {
            let key: Ident = input.parse()?;
            let _: Token![=] = input.parse()?;
            match key.to_string().as_str() {
                "package" => {
                    let s: LitStr = input.parse()?;
                    args.package = Some(s.value());
                }
                "name" => {
                    let s: LitStr = input.parse()?;
                    args.name = Some(s.value());
                }
                _ => {
                    skip_attr_value(input)?;
                }
            }
            if input.peek(Token![,]) {
                let _: Token![,] = input.parse()?;
            }
        }
        Ok(args)
    }
}

#[derive(Default)]
struct ConnectRpcMethodArgs {
    stream_kind: Option<ConnectStreamKind>,
    idempotent: Option<bool>,
}

impl Parse for ConnectRpcMethodArgs {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let mut args = Self::default();
        while !input.is_empty() {
            let key: Ident = input.parse()?;
            if input.peek(Token![=]) {
                let _: Token![=] = input.parse()?;
                match key.to_string().as_str() {
                    "idempotent" => {
                        let b: LitBool = input.parse()?;
                        args.idempotent = Some(b.value());
                    }
                    "stream" => {
                        let s: LitStr = input.parse()?;
                        args.stream_kind = match s.value().as_str() {
                            "server" | "server_stream" => Some(ConnectStreamKind::ServerStream),
                            "client" | "client_stream" => Some(ConnectStreamKind::ClientStream),
                            "bidi" | "bidi_stream" => Some(ConnectStreamKind::BidiStream),
                            _ => Some(ConnectStreamKind::Unary),
                        };
                    }
                    _ => skip_attr_value(input)?,
                }
            } else {
                match key.to_string().as_str() {
                    "unary" => args.stream_kind = Some(ConnectStreamKind::Unary),
                    "server_stream" => args.stream_kind = Some(ConnectStreamKind::ServerStream),
                    "client_stream" => args.stream_kind = Some(ConnectStreamKind::ClientStream),
                    "bidi_stream" => args.stream_kind = Some(ConnectStreamKind::BidiStream),
                    "idempotent" => args.idempotent = Some(true),
                    _ => {}
                }
            }
            if input.peek(Token![,]) {
                let _: Token![,] = input.parse()?;
            }
        }
        Ok(args)
    }
}

fn parse_type_or_str(input: ParseStream<'_>) -> syn::Result<String> {
    if input.peek(LitStr) {
        let s: LitStr = input.parse()?;
        return Ok(s.value());
    }
    let path: syn::Path = input.parse()?;
    Ok(path
        .segments
        .last()
        .map_or_else(String::new, |seg| seg.ident.to_string()))
}

fn skip_attr_value(input: ParseStream<'_>) -> syn::Result<()> {
    while !input.is_empty() && !input.peek(Token![,]) {
        let _: TokenTree = input.parse()?;
    }
    Ok(())
}

fn http_method_from_attr(attr: &Attribute) -> Option<&'static str> {
    let segs: Vec<String> = attr
        .path()
        .segments
        .iter()
        .map(|s| s.ident.to_string())
        .collect();
    let last = segs.last()?.as_str();
    match last {
        "http_get" => Some("GET"),
        "http_post" => Some("POST"),
        "http_put" => Some("PUT"),
        "http_patch" => Some("PATCH"),
        "http_delete" => Some("DELETE"),
        "http_head" => Some("HEAD"),
        "http_options" => Some("OPTIONS"),
        "get" if is_http_attr_prefix(&segs) => Some("GET"),
        "post" if is_http_attr_prefix(&segs) => Some("POST"),
        "put" if is_http_attr_prefix(&segs) => Some("PUT"),
        "patch" if is_http_attr_prefix(&segs) => Some("PATCH"),
        "delete" if is_http_attr_prefix(&segs) => Some("DELETE"),
        "head" if is_http_attr_prefix(&segs) => Some("HEAD"),
        "options" if is_http_attr_prefix(&segs) => Some("OPTIONS"),
        _ => None,
    }
}

fn is_http_attr_prefix(segs: &[String]) -> bool {
    segs.len() == 1
        || segs
            .iter()
            .any(|s| s == "foundation_http" || s == "foundation_macros")
}

fn is_connect_service_attr(attr: &Attribute) -> bool {
    let segs: Vec<String> = attr
        .path()
        .segments
        .iter()
        .map(|s| s.ident.to_string())
        .collect();
    matches!(segs.last().map(String::as_str), Some("service" | "connect_service"))
}

fn is_mcp_tool_attr(attr: &Attribute) -> bool {
    let segs: Vec<String> = attr
        .path()
        .segments
        .iter()
        .map(|s| s.ident.to_string())
        .collect();
    match segs.last().map(String::as_str) {
        Some("mcp_tool") => true,
        Some("tool") => segs
            .iter()
            .any(|s| s == "foundation_mcp" || s == "mcp" || s == "foundation_macros"),
        _ => false,
    }
}

fn attr_matches_last(attr: &Attribute, expected: &str) -> bool {
    attr.path()
        .segments
        .last()
        .is_some_and(|seg| seg.ident == expected)
}

fn has_json_schema_derive(attrs: &[Attribute]) -> bool {
    for attr in attrs {
        if !attr.path().is_ident("derive") {
            continue;
        }
        let mut found = false;
        let _ = attr.parse_nested_meta(|meta| {
            if meta
                .path
                .segments
                .last()
                .is_some_and(|s| s.ident == "JsonSchema")
            {
                found = true;
            }
            Ok(())
        });
        if found {
            return true;
        }
    }
    false
}

fn extract_doc_comment(attrs: &[Attribute]) -> Option<String> {
    let mut lines = Vec::new();
    for attr in attrs {
        if !attr.path().is_ident("doc") {
            continue;
        }
        if let Meta::NameValue(nv) = &attr.meta {
            if let Expr::Lit(expr_lit) = &nv.value {
                if let Lit::Str(lit) = &expr_lit.lit {
                    lines.push(lit.value().trim().to_string());
                }
            }
        }
    }
    if lines.is_empty() {
        None
    } else {
        Some(lines.join("\n"))
    }
}

fn extract_serde_rename(attrs: &[Attribute]) -> Option<String> {
    let mut rename = None;
    for attr in attrs {
        if !attr.path().is_ident("serde") {
            continue;
        }
        let _ = attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("rename") {
                let value = meta.value()?;
                let lit: LitStr = value.parse()?;
                rename = Some(lit.value());
            }
            Ok(())
        });
    }
    rename
}

fn extract_serde_rename_all(attrs: &[Attribute]) -> Option<String> {
    let mut rename_all = None;
    for attr in attrs {
        if !attr.path().is_ident("serde") {
            continue;
        }
        let _ = attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("rename_all") {
                let value = meta.value()?;
                let lit: LitStr = value.parse()?;
                rename_all = Some(lit.value());
            }
            Ok(())
        });
    }
    rename_all
}

fn has_serde_skip(attrs: &[Attribute]) -> bool {
    let mut skip = false;
    for attr in attrs {
        if !attr.path().is_ident("serde") {
            continue;
        }
        let _ = attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("skip") {
                skip = true;
            }
            Ok(())
        });
    }
    skip
}

fn apply_rename_all(name: &str, rule: Option<&str>) -> String {
    match rule {
        Some("camelCase") => snake_to_camel(name),
        Some("PascalCase") => snake_to_pascal(name),
        Some("snake_case") => pascal_to_snake(name),
        Some("SCREAMING_SNAKE_CASE") => pascal_to_snake(name).to_ascii_uppercase(),
        Some("kebab-case") => pascal_to_snake(name).replace('_', "-"),
        _ => name.to_string(),
    }
}

// ---------------------------------------------------------------------------
// Path and signature helpers

fn normalize_route_path(raw: &str) -> String {
    let with_leading = if raw.starts_with('/') {
        raw.to_string()
    } else {
        format!("/{raw}")
    };
    with_leading
        .split('/')
        .map(|seg| {
            if let Some(param) = seg.strip_prefix(':') {
                format!("{{{param}}}")
            } else {
                seg.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("/")
}

fn extract_path_param_names(path: &str) -> Vec<String> {
    let mut names = Vec::new();
    for seg in path.split('/') {
        if let Some(inner) = seg.strip_prefix('{').and_then(|s| s.strip_suffix('}')) {
            if !inner.is_empty() {
                names.push(inner.to_string());
            }
        }
    }
    names
}

fn extract_fn_param_types(sig: &Signature) -> BTreeMap<String, SchemaType> {
    let mut out = BTreeMap::new();
    for arg in &sig.inputs {
        if let FnArg::Typed(pat_ty) = arg {
            if let syn::Pat::Ident(ident) = &*pat_ty.pat {
                let (ty, _) = rust_type_to_schema_type(&pat_ty.ty);
                out.insert(ident.ident.to_string(), ty);
            }
        }
    }
    out
}

fn infer_http_signature_schemas(
    sig: &Signature,
    path_params: &[String],
) -> (
    Option<String>,
    Vec<QueryParamSpec>,
    Option<String>,
    Option<String>,
    bool,
) {
    let mut req_schema = None;
    let mut query_params = Vec::new();

    for arg in &sig.inputs {
        let FnArg::Typed(pat_ty) = arg else {
            continue;
        };
        let param_name = match &*pat_ty.pat {
            syn::Pat::Ident(ident) => ident.ident.to_string(),
            _ => String::new(),
        };
        if path_params.iter().any(|p| p == &param_name) {
            continue;
        }
        if let Some((outer, inner)) = outer_and_first_generic(&pat_ty.ty) {
            match outer.as_str() {
                "Json" => {
                    if let Some(name) = unwrap_primary_type_name(inner) {
                        req_schema = Some(name);
                    }
                    continue;
                }
                "Query" => {
                    if let Some(name) = unwrap_primary_type_name(inner) {
                        query_params.push(QueryParamSpec {
                            name: if param_name.is_empty() {
                                "query".to_string()
                            } else {
                                param_name
                            },
                            ty: name,
                            required: true,
                            description: None,
                        });
                    }
                    continue;
                }
                "Path" => continue,
                _ => {}
            }
        }
        if let Some(name) = unwrap_primary_type_name(&pat_ty.ty) {
            if !is_context_type_name(&name) && !is_builtin_type_name(&name) && req_schema.is_none()
            {
                req_schema = Some(name);
            }
        }
    }

    let mut res_schema = None;
    let mut err_schema = None;
    let mut sse = false;

    if let ReturnType::Type(_, ty) = &sig.output {
        inspect_http_return_type(ty, &mut res_schema, &mut err_schema, &mut sse);
    }

    (req_schema, query_params, res_schema, err_schema, sse)
}

fn inspect_http_return_type(
    ty: &Type,
    res_schema: &mut Option<String>,
    err_schema: &mut Option<String>,
    sse: &mut bool,
) {
    if let Type::Path(tp) = ty {
        if let Some(last) = tp.path.segments.last() {
            let ident = last.ident.to_string();
            match ident.as_str() {
                "Result" => {
                    if let PathArguments::AngleBracketed(args) = &last.arguments {
                        let mut types = args.args.iter().filter_map(|a| match a {
                            GenericArgument::Type(t) => Some(t),
                            _ => None,
                        });
                        if let Some(ok_ty) = types.next() {
                            inspect_http_return_type(ok_ty, res_schema, err_schema, sse);
                        }
                        if let Some(err_ty) = types.next() {
                            if let Some(name) = unwrap_primary_type_name(err_ty) {
                                if !is_builtin_type_name(&name) {
                                    *err_schema = Some(name);
                                }
                            }
                        }
                        return;
                    }
                }
                "Sse" | "SseStream" => {
                    *sse = true;
                    if let Some((_, inner)) = outer_and_first_generic(ty) {
                        *res_schema = unwrap_primary_type_name(inner);
                    }
                    return;
                }
                "Json" | "Response" => {
                    if let Some((_, inner)) = outer_and_first_generic(ty) {
                        *res_schema = unwrap_primary_type_name(inner);
                    }
                    return;
                }
                _ => {}
            }
        }
    }
    if let Some(name) = unwrap_primary_type_name(ty) {
        if !is_builtin_type_name(&name) {
            *res_schema = Some(name);
        }
    }
}

fn infer_connect_stream_kind(sig: &Signature) -> ConnectStreamKind {
    let mut client_stream = false;
    let mut server_stream = false;
    let mut bidi = false;

    for arg in &sig.inputs {
        if let FnArg::Typed(pat_ty) = arg {
            if let Some((outer, _)) = outer_and_first_generic(&pat_ty.ty) {
                if matches!(outer.as_str(), "ClientStream" | "Stream" | "Streaming") {
                    client_stream = true;
                }
            }
        }
    }

    if let ReturnType::Type(_, ty) = &sig.output {
        if contains_type_ident(ty, "BidiStream") {
            bidi = true;
        } else if contains_type_ident(ty, "ServerStream") || contains_type_ident(ty, "Stream") {
            server_stream = true;
        }
    }

    if bidi || (client_stream && server_stream) {
        ConnectStreamKind::BidiStream
    } else if server_stream {
        ConnectStreamKind::ServerStream
    } else if client_stream {
        ConnectStreamKind::ClientStream
    } else {
        ConnectStreamKind::Unary
    }
}

fn extract_connect_req_res(sig: &Signature) -> (String, String) {
    let mut req = String::from("serde_json::Value");
    for arg in &sig.inputs {
        let FnArg::Typed(pat_ty) = arg else {
            continue;
        };
        if let Some(name) = unwrap_connect_payload_type(&pat_ty.ty) {
            if !is_context_type_name(&name) {
                req = name;
                break;
            }
        }
    }

    let res = match &sig.output {
        ReturnType::Default => String::from("()"),
        ReturnType::Type(_, ty) => {
            unwrap_connect_payload_type(ty).unwrap_or_else(|| String::from("serde_json::Value"))
        }
    };

    (req, res)
}

fn unwrap_connect_payload_type(ty: &Type) -> Option<String> {
    if let Type::Path(tp) = ty {
        if let Some(last) = tp.path.segments.last() {
            let ident = last.ident.to_string();
            if matches!(
                ident.as_str(),
                "Result"
                    | "Request"
                    | "Response"
                    | "ServerStream"
                    | "ClientStream"
                    | "BidiStream"
                    | "Stream"
                    | "Streaming"
                    | "BoxStream"
                    | "Pin"
                    | "Box"
            ) {
                if let PathArguments::AngleBracketed(args) = &last.arguments {
                    let type_args: Vec<&Type> = args
                        .args
                        .iter()
                        .filter_map(|a| match a {
                            GenericArgument::Type(t) => Some(t),
                            _ => None,
                        })
                        .collect();
                    if ident == "BidiStream" && type_args.len() >= 2 {
                        return unwrap_connect_payload_type(type_args[1]);
                    }
                    if let Some(first) = type_args.first() {
                        return unwrap_connect_payload_type(first);
                    }
                }
            }
            return Some(ident);
        }
    }
    None
}

fn contains_type_ident(ty: &Type, target: &str) -> bool {
    if let Type::Path(tp) = ty {
        for seg in &tp.path.segments {
            if seg.ident == target {
                return true;
            }
            if let PathArguments::AngleBracketed(args) = &seg.arguments {
                for arg in &args.args {
                    if let GenericArgument::Type(inner) = arg {
                        if contains_type_ident(inner, target) {
                            return true;
                        }
                    }
                }
            }
        }
    }
    false
}

fn outer_and_first_generic(ty: &Type) -> Option<(String, &Type)> {
    let Type::Path(tp) = ty else {
        return None;
    };
    let last = tp.path.segments.last()?;
    let PathArguments::AngleBracketed(args) = &last.arguments else {
        return None;
    };
    let inner = args.args.iter().find_map(|arg| match arg {
        GenericArgument::Type(t) => Some(t),
        _ => None,
    })?;
    Some((last.ident.to_string(), inner))
}

fn unwrap_primary_type_name(ty: &Type) -> Option<String> {
    match ty {
        Type::Reference(r) => unwrap_primary_type_name(&r.elem),
        Type::Path(tp) => {
            let last = tp.path.segments.last()?;
            let ident = last.ident.to_string();
            if matches!(ident.as_str(), "Option" | "Box" | "Arc" | "Json") {
                if let Some((_, inner)) = outer_and_first_generic(ty) {
                    return unwrap_primary_type_name(inner);
                }
            }
            Some(ident)
        }
        _ => None,
    }
}

fn extract_return_primary_type(output: &ReturnType) -> Option<String> {
    let ReturnType::Type(_, ty) = output else {
        return None;
    };
    if let Some((outer, inner)) = outer_and_first_generic(ty) {
        if outer == "Result" {
            return unwrap_primary_type_name(inner);
        }
    }
    unwrap_primary_type_name(ty)
}

fn rust_type_to_schema_type(ty: &Type) -> (SchemaType, bool) {
    if let Type::Reference(r) = ty {
        return rust_type_to_schema_type(&r.elem);
    }
    if let Type::Tuple(t) = ty {
        if t.elems.is_empty() {
            return (SchemaType::Null, true);
        }
    }
    let Type::Path(tp) = ty else {
        return (SchemaType::Any, true);
    };
    let Some(last) = tp.path.segments.last() else {
        return (SchemaType::Any, true);
    };
    let ident = last.ident.to_string();
    match ident.as_str() {
        "Option" => {
            if let Some((_, inner)) = outer_and_first_generic(ty) {
                let (inner_schema, _) = rust_type_to_schema_type(inner);
                return (inner_schema, false);
            }
            (SchemaType::Any, false)
        }
        "Vec" | "BTreeSet" | "HashSet" => {
            if let Some((_, inner)) = outer_and_first_generic(ty) {
                let (inner_schema, _) = rust_type_to_schema_type(inner);
                return (SchemaType::Array(Box::new(inner_schema)), true);
            }
            (SchemaType::Array(Box::new(SchemaType::Any)), true)
        }
        "HashMap" | "BTreeMap" => {
            if let PathArguments::AngleBracketed(args) = &last.arguments {
                let mut tys = args.args.iter().filter_map(|a| match a {
                    GenericArgument::Type(t) => Some(t),
                    _ => None,
                });
                let _key = tys.next();
                if let Some(val_ty) = tys.next() {
                    let (val_schema, _) = rust_type_to_schema_type(val_ty);
                    return (SchemaType::Map(Box::new(val_schema)), true);
                }
            }
            (SchemaType::Map(Box::new(SchemaType::Any)), true)
        }
        "Box" | "Arc" => {
            if let Some((_, inner)) = outer_and_first_generic(ty) {
                return rust_type_to_schema_type(inner);
            }
            (SchemaType::Any, true)
        }
        "String" | "str" | "Uuid" | "DateTime" => (SchemaType::String, true),
        "i8" | "i16" | "i32" | "i64" | "i128" | "isize" | "u8" | "u16" | "u32" | "u64" | "u128"
        | "usize" => (SchemaType::Integer, true),
        "f32" | "f64" => (SchemaType::Number, true),
        "bool" => (SchemaType::Boolean, true),
        "Value" => (SchemaType::Any, true),
        other => (SchemaType::Ref(other.to_string()), true),
    }
}

fn schema_type_param_label(ty: &SchemaType) -> String {
    match ty {
        SchemaType::Integer => "integer".to_string(),
        SchemaType::Number => "number".to_string(),
        SchemaType::Boolean => "boolean".to_string(),
        _ => "string".to_string(),
    }
}

fn is_context_type_name(name: &str) -> bool {
    matches!(
        name,
        "Ctx" | "Context" | "SimpleIncomingRequest" | "HttpRequest" | "Request" | "RouteParams"
    )
}

fn is_builtin_type_name(name: &str) -> bool {
    matches!(
        name,
        "()" | "String"
            | "str"
            | "bool"
            | "i8"
            | "i16"
            | "i32"
            | "i64"
            | "i128"
            | "isize"
            | "u8"
            | "u16"
            | "u32"
            | "u64"
            | "u128"
            | "usize"
            | "f32"
            | "f64"
            | "Value"
            | "serde_json::Value"
            | "Vec"
            | "Bytes"
    )
}

fn snake_to_pascal(input: &str) -> String {
    input
        .split('_')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                None => String::new(),
                Some(first) => first.to_ascii_uppercase().to_string() + chars.as_str(),
            }
        })
        .collect()
}

fn snake_to_camel(input: &str) -> String {
    let pascal = snake_to_pascal(input);
    let mut chars = pascal.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => first.to_ascii_lowercase().to_string() + chars.as_str(),
    }
}

fn pascal_to_snake(input: &str) -> String {
    let mut out = String::new();
    for (idx, ch) in input.chars().enumerate() {
        if ch.is_uppercase() {
            if idx > 0 {
                out.push('_');
            }
            out.push(ch.to_ascii_lowercase());
        } else {
            out.push(ch);
        }
    }
    out
}
