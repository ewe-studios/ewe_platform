//! Endpoint extraction from `OpenAPI` specs.
//!
//! WHY: Extract endpoint metadata from both standard `OpenAPI` paths and GCP Discovery resources.
//!
//! WHAT: `EndpointExtractor` with format-aware extraction logic.
//!
//! HOW: Iterates paths (`OpenAPI`) or resources (GCP) and extracts operation metadata.

use crate::classifier::OperationTypeClassifier;
use crate::endpoint::{EndpointInfo, GcpParameter, OperationType, RawRequestBody, ResponseType};
use crate::spec::{GcpMethod, OpenApiSpec, Operation, Response, Schema};
use crate::type_resolver::TypeResolver;
use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;

/// Extracts endpoints from `OpenAPI` specs.
pub struct EndpointExtractor {
    spec: Arc<OpenApiSpec>,
    resolver: TypeResolver,
}

impl EndpointExtractor {
    /// Create extractor from spec.
    #[must_use]
    pub fn new(spec: Arc<OpenApiSpec>) -> Self {
        let schemas = spec.all_schemas();
        let schema_map: BTreeMap<String, Schema> = schemas
            .into_iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        let resolver = TypeResolver::new(Arc::new(schema_map));
        Self { spec, resolver }
    }

    /// Extract all endpoints from the spec.
    /// Handles both `OpenAPI` 3.x and GCP Discovery formats.
    #[must_use]
    pub fn extract_all(&self) -> Vec<EndpointInfo> {
        let mut endpoints = Vec::new();

        // Try standard OpenAPI paths first
        endpoints.extend(self.extract_from_paths());

        // Try GCP Discovery resources
        endpoints.extend(self.extract_from_resources());

        // Deduplicate by operation_id + method and filter out deprecated
        let mut seen = HashSet::new();
        endpoints.retain(|e| {
            if e.deprecated {
                return false; // Filter out deprecated endpoints
            }
            let key = format!("{}:{}", e.operation_id, e.method);
            seen.insert(key)
        });

        endpoints
    }

    /// Extract endpoints from standard `OpenAPI` paths.
    #[must_use]
    pub fn extract_from_paths(&self) -> Vec<EndpointInfo> {
        let mut endpoints = Vec::new();
        let base_url = self.spec.base_url();

        for (path, path_item) in &self.spec.paths {
            let methods = [
                ("GET", &path_item.get),
                ("POST", &path_item.post),
                ("PUT", &path_item.put),
                ("PATCH", &path_item.patch),
                ("DELETE", &path_item.delete),
                ("HEAD", &path_item.head),
            ];

            for (method_name, operation_opt) in methods {
                if let Some(operation) = operation_opt {
                    if let Some(info) =
                        self.extract_operation(operation, path, method_name, base_url.as_deref())
                    {
                        endpoints.push(info);
                    }
                }
            }
        }

        endpoints
    }

    /// Extract endpoints from GCP Discovery resources (recursive).
    #[must_use]
    pub fn extract_from_resources(&self) -> Vec<EndpointInfo> {
        let mut endpoints = Vec::new();
        let base_url = self.spec.base_url();

        if let Some(resources) = &self.spec.resources {
            Self::extract_resources_recursive(resources, &mut endpoints, base_url.as_deref());
        }

        endpoints
    }

    /// The request body of `operation`, with its `$ref` resolved.
    fn resolve_request_body(
        &self,
        body: Option<&crate::spec::RequestBody>,
    ) -> Option<crate::spec::RequestBody> {
        let body = body?;
        if body.content.is_some() {
            return Some(body.clone());
        }
        let reference = body.ref_path.as_ref()?;
        let name = reference.rsplit('/').next()?;
        self.spec
            .components
            .as_ref()?
            .request_bodies
            .get(name)
            .cloned()
    }

    /// Recursively extract endpoints from GCP resources.
    fn extract_resources_recursive(
        resources: &BTreeMap<String, crate::spec::Resource>,
        endpoints: &mut Vec<EndpointInfo>,
        base_url: Option<&str>,
    ) {
        for resource in resources.values() {
            // Extract methods from this resource
            if let Some(methods) = &resource.methods {
                for method in methods.values() {
                    if let Some(info) = Self::extract_gcp_method(method, base_url) {
                        endpoints.push(info);
                    }
                }
            }

            // Recurse into nested resources
            if let Some(nested) = &resource.resources {
                Self::extract_resources_recursive(nested, endpoints, base_url);
            }
        }
    }

    /// Extract endpoint info from an `OpenAPI` operation.
    fn extract_operation(
        &self,
        operation: &Operation,
        path: &str,
        method: &str,
        base_url: Option<&str>,
    ) -> Option<EndpointInfo> {
        let operation_id = operation.operation_id.clone()?;

        // Extract path parameters from path template
        let path_params = EndpointInfo::extract_path_params(path);

        // Extract parameters from parameters array
        let (mut param_path, param_query) = if let Some(parameters) = &operation.parameters {
            EndpointInfo::extract_parameters(parameters)
        } else {
            (Vec::new(), Vec::new())
        };

        let array_query_params = operation
            .parameters
            .as_deref()
            .map_or_default(EndpointInfo::extract_array_query_params);

        let boolean_query_params = operation
            .parameters
            .as_deref()
            .map_or_default(EndpointInfo::extract_boolean_query_params);

        // Use path template params if parameter array didn't provide path params
        if param_path.is_empty() && !path_params.is_empty() {
            param_path.clone_from(&path_params);
        }

        let path = operation.discovery_path.as_deref().unwrap_or(path);
        if operation.discovery_path.is_some() {
            param_path.clone_from(&operation.discovery_path_parameters);
        }

        // A shared request body is named with a `$ref` (the Cloudflare Worker
        // upload does this), so resolve it first.
        let request_body = self.resolve_request_body(operation.request_body.as_ref());

        // Extract request type - handle arrays by wrapping in Vec<>
        let request_type = request_body
            .as_ref()
            .and_then(|rb| rb.content.as_ref())
            .and_then(|content| content.get("application/json"))
            .and_then(|media| media.schema.as_ref())
            .and_then(|schema| self.resolver.resolve_request_body_type(schema));

        // A body with no JSON form is sent raw (a tar archive, plain text), or
        // built from named parts when it is `multipart/form-data`.
        let raw_request_body = request_body.as_ref().and_then(|rb| {
            let content = rb.content.as_ref()?;
            if content.contains_key("application/json") {
                return None;
            }
            if content.contains_key("multipart/form-data") {
                return Some(RawRequestBody {
                    media_type: "multipart/form-data".to_string(),
                    required: rb.required,
                    multipart: true,
                });
            }
            content
                .keys()
                .find(|media_type| media_type.as_str() != "application/x-www-form-urlencoded")
                .map(|media_type| RawRequestBody {
                    media_type: media_type.clone(),
                    required: rb.required,
                    multipart: false,
                })
        });

        // Extract response type from success status codes
        let (response_type, success_codes, error_types) =
            self.extract_responses(&operation.responses);

        let mut endpoint = EndpointInfo {
            operation_id,
            method: method.to_string(),
            path: path.to_string(),
            path_params: param_path,
            query_params: param_query,
            array_query_params,
            boolean_query_params,
            request_type,
            raw_request_body,
            response_type,
            error_types,
            success_codes,
            base_url: base_url.map(str::to_string),
            summary: operation.summary.clone(),
            operation_type: OperationType::Read, // Temporary, will be classified below
            deprecated: operation.deprecated,
        };

        // Classify the operation type
        endpoint.operation_type = OperationTypeClassifier::classify(&endpoint);

        Some(endpoint)
    }

    /// Extract responses from operation responses.
    fn extract_responses(
        &self,
        responses: &BTreeMap<String, Response>,
    ) -> (Option<ResponseType>, Vec<String>, BTreeMap<String, String>) {
        let mut response_type: Option<ResponseType> = None;
        let mut success_codes = Vec::new();
        let mut error_types = BTreeMap::new();

        let success_priority = ["200", "201", "202", "204", "default"];

        for (status, response) in responses {
            if status.starts_with('2') {
                success_codes.push(status.clone());

                // Get response type for first success code (priority order)
                if response_type.is_none() {
                    response_type = self.resolver.get_response_type(response);

                    // Handle 204 No Content specially
                    if status == "204" && response_type.is_none() {
                        response_type = Some(ResponseType::NoContent);
                    }
                }
            } else if status.starts_with(['4', '5']) {
                // Extract error type - use resolver to ensure type is generatable
                if let Some(content) = &response.content {
                    if let Some(media) = content.get("application/json") {
                        if let Some(schema) = &media.schema {
                            if let Some(ref_path) = &schema.ref_path {
                                if let Some(resolved) = self.resolver.resolve_ref(ref_path) {
                                    error_types.insert(status.clone(), resolved);
                                }
                            }
                        }
                    }
                }
            }
        }

        // Sort success codes by priority
        success_codes.sort_by(|a, b| {
            let a_idx = success_priority.iter().position(|s| s == a).unwrap_or(99);
            let b_idx = success_priority.iter().position(|s| s == b).unwrap_or(99);
            a_idx.cmp(&b_idx)
        });

        (response_type, success_codes, error_types)
    }

    /// Extract endpoint info from a GCP method.
    #[allow(clippy::too_many_lines)] // One template per generated unit; splitting it is a refactor, not part of this lint pass.
    fn extract_gcp_method(method: &GcpMethod, base_url: Option<&str>) -> Option<EndpointInfo> {
        let operation_id = method.id.clone()?;

        // For GCP Discovery v2 APIs, `path` uses resource name expansion
        // like {+parent} or {+name} where a single param holds the full
        // resource path (e.g. "projects/foo/locations/us-central1").
        // flatPath shows an expanded form with segment placeholders that
        // often don't match parameterOrder at all.
        // Always prefer `path` — it matches parameterOrder directly.
        let path = method
            .path
            .as_deref()
            .unwrap_or_else(|| method.flat_path.as_deref().unwrap_or(""));

        // Extract parameters
        let params: BTreeMap<String, GcpParameter> =
            method.parameters.as_ref().map_or_default(|p| {
                p.iter()
                    .map(|(k, v)| {
                        (
                            k.clone(),
                            GcpParameter {
                                param_type: v.param_type.clone(),
                                format: v.format.clone(),
                                required: v.required,
                                description: v.description.clone(),
                                location: v.location.clone(),
                            },
                        )
                    })
                    .collect()
            });

        // Extract path placeholders from the path template (e.g., {folder} from /v1/folders/{folder}).
        // GCP v2 uses resource expansion prefix {+name} — strip the `+`.
        let placeholder_re =
            regex::Regex::new(r"\{([^}]+)\}").expect("hard-coded placeholder regex must compile");
        let path_placeholders: Vec<String> = placeholder_re
            .captures_iter(path)
            .map(|cap| {
                let name = cap[1].to_string();
                name.strip_prefix('+').unwrap_or(&name).to_string()
            })
            .collect();

        // Get parameterOrder for path params
        let parameter_order: Vec<String> = method.parameter_order.clone().unwrap_or_default();

        // Match placeholders with parameters. Priority:
        //   1. Direct name match between placeholder and a param with location="path"
        //   2. Positional match via parameterOrder (placeholder position = parameterOrder position)
        let mut path_params = Vec::new();
        let mut used_params = std::collections::HashSet::new();

        // Strategy 1: direct name match — each placeholder whose name appears in `params`
        // as a path-typed parameter gets matched directly.
        for placeholder in &path_placeholders {
            if let Some(param) = params.get(placeholder) {
                if param.location.as_deref() == Some("path") || param.location.is_none() {
                    path_params.push(placeholder.clone());
                    used_params.insert(placeholder.clone());
                    continue; // already matched
                }
            }
            // Strategy 2: positional match via parameterOrder
            if let Some(pos) = path_placeholders.iter().position(|p| p == placeholder) {
                if pos < parameter_order.len() {
                    let param_name = &parameter_order[pos];
                    if let Some(param) = params.get(param_name) {
                        if param.location.as_deref() == Some("path") || param.location.is_none() {
                            path_params.push(param_name.clone());
                            used_params.insert(param_name.clone());
                        }
                    }
                }
            }
        }

        // Extract query parameters
        let mut query_params = Vec::new();
        for (param_name, param) in &params {
            if !used_params.contains(param_name) {
                if param.location.as_deref() == Some("path") {
                    // Already handled above as a path parameter.
                } else {
                    // "query" or unspecified locations default to query parameters.
                    query_params.push(param_name.clone());
                }
            }
        }

        // Extract request type
        let request_type = method
            .request_body
            .as_ref()
            .and_then(|rb| rb.ref_path.as_ref())
            .map(|ref_path| {
                let name = ref_path.trim_start_matches("#/components/schemas/");
                let name = name.trim_start_matches("#/schemas/");
                TypeResolver::rename_if_keyword(TypeResolver::to_pascal_case(name))
            });

        // Extract response type
        let response_type = method
            .response
            .as_ref()
            .and_then(|resp| resp.ref_path.as_ref())
            .map(|ref_path| {
                let name = ref_path.trim_start_matches("#/components/schemas/");
                let name = name.trim_start_matches("#/schemas/");
                let normalized = TypeResolver::to_pascal_case(name);
                ResponseType::Generated(TypeResolver::rename_if_keyword(normalized))
            });

        let mut endpoint = EndpointInfo {
            operation_id,
            method: method
                .http_method
                .clone()
                .unwrap_or_else(|| "GET".to_string()),
            path: path.to_string(),
            path_params,
            query_params,
            array_query_params: Vec::new(),
            boolean_query_params: Vec::new(),
            request_type,
            raw_request_body: None,
            response_type,
            error_types: BTreeMap::new(), // GCP typically uses a common error type
            success_codes: vec!["200".to_string()],
            base_url: base_url.map(str::to_string),
            summary: method.description.clone(),
            operation_type: OperationType::Read, // Temporary, will be classified below
            deprecated: false,                   // GCP methods don't have a deprecated field
        };

        // Classify the operation type
        endpoint.operation_type = OperationTypeClassifier::classify(&endpoint);

        Some(endpoint)
    }
}
