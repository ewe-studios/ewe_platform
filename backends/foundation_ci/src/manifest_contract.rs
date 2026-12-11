//! Check the manifest contract (spec 78) in process.
//!
//! `--check-schema` validates the schema document and every fixture with a
//! small JSON Schema subset. `--check-copies` compares each consumer copy with
//! the canonical file by SHA-256.
use clap::Args;
use foundation_tasks::{TaskContext, TaskError, TaskResult, TaskSet};
use regex::Regex;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    fs,
    io::Read,
    path::{Path, PathBuf},
};

const DRAFT: &str = "https://json-schema.org/draft/2020-12/schema";
const SPEC_DIR: &str = "specifications/completed/78-manifest-contract";

/// Each invalid fixture must fail at this JSON path. The file name names the rule.
const EXPECTED_INVALID: [(&str, &str, &str); 5] = [
    (
        "v3-version-2.json",
        "/manifest_version",
        "UnsupportedManifestVersion",
    ),
    ("v5-duplicate-name.json", "/entries/1/name", "Validation"),
    (
        "v6-unknown-kind.json",
        "/entries/0/source/kind",
        "UnknownKind",
    ),
    ("v7-http-url.json", "/entries/0/source/url", "Validation"),
    (
        "v7-bad-sha256.json",
        "/entries/0/source/sha256",
        "Validation",
    ),
];

/// The directories where the two readers keep their copies.
const CONSUMERS: [(&str, &str); 2] = [
    (
        "installer",
        "backends/foundation_installer/tests/fixtures/manifest",
    ),
    (
        "registrar",
        "backends/foundation_registrar/tests/fixtures/manifest",
    ),
];

const SOURCE_KINDS: [&str; 6] = [
    "github-release",
    "url",
    "cargo",
    "apt",
    "mise",
    "docker-image",
];
const DEPLOY_KINDS: [&str; 3] = ["systemd", "docker", "none"];
const SCHEMA_TYPES: [&str; 7] = [
    "object", "array", "string", "integer", "number", "boolean", "null",
];

#[derive(Args)]
struct ManifestContract {
    /// Validate the schema and every fixture.
    #[arg(long)]
    check_schema: bool,
    /// Compare each consumer copy with the canonical file.
    #[arg(long)]
    check_copies: bool,
}

pub(crate) fn register(set: &mut TaskSet) -> TaskResult {
    set.add(
        "manifest-contract",
        "Validate the manifest schema, fixtures, and consumer copies",
        run,
    )?;
    set.expose("manifest-contract", &["manifest-contract"])
}

async fn run(_ctx: TaskContext, args: ManifestContract) -> TaskResult {
    if !args.check_schema && !args.check_copies {
        return Err(TaskError::operation(
            "give --check-schema, --check-copies, or both",
        ));
    }
    let root = std::env::current_dir().map_err(TaskError::operation)?;
    let mut failed = false;
    if args.check_schema {
        failed |= !check_schema(&root)?;
    }
    if args.check_copies {
        failed |= !check_copies(&root)?;
    }
    if failed {
        Err(TaskError::operation("manifest contract check failed"))
    } else {
        Ok(())
    }
}

#[derive(Debug, Clone)]
struct Fault {
    path: String,
    message: String,
}

impl Fault {
    fn show(&self) -> String {
        format!("{}: {}", self.path_or_root(), self.message)
    }

    fn path_or_root(&self) -> &str {
        if self.path.is_empty() {
            "/"
        } else {
            &self.path
        }
    }
}

fn join(path: &str, part: impl std::fmt::Display) -> String {
    format!("{path}/{part}")
}

fn report(message: &str) {
    if std::env::var_os("GITHUB_ACTIONS").is_some() {
        println!("::error::{message}");
    } else {
        eprintln!("error: {message}");
    }
}

fn json_type(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
        Value::Number(number) if number.is_i64() || number.is_u64() => "integer",
        Value::Number(_) => "number",
    }
}

/// JSON equality. It keeps `true` apart from `1`, as JSON Schema does.
fn json_equal(left: &Value, right: &Value) -> bool {
    match (left, right) {
        (Value::Bool(a), Value::Bool(b)) => a == b,
        (Value::Null, Value::Null) => true,
        (Value::String(a), Value::String(b)) => a == b,
        (Value::Array(a), Value::Array(b)) => {
            a.len() == b.len() && a.iter().zip(b).all(|(a, b)| json_equal(a, b))
        }
        (Value::Object(a), Value::Object(b)) => {
            a.len() == b.len()
                && a.iter()
                    .all(|(key, value)| b.get(key).is_some_and(|other| json_equal(value, other)))
        }
        (Value::Number(a), Value::Number(b)) => a.as_f64() == b.as_f64(),
        _ => false,
    }
}

/// True when `value` matches one JSON Schema type name.
fn type_matches(value: &Value, name: &str) -> Result<bool, String> {
    Ok(match name {
        "object" => value.is_object(),
        "array" => value.is_array(),
        "string" => value.is_string(),
        "boolean" => value.is_boolean(),
        "null" => value.is_null(),
        "integer" => match value {
            Value::Number(number) => {
                number.is_i64()
                    || number.is_u64()
                    || number.as_f64().is_some_and(|f| f.fract() == 0.0)
            }
            _ => false,
        },
        "number" => value.is_number(),
        other => return Err(format!("unknown JSON Schema type {other:?}")),
    })
}

/// Resolve a local `#/...` JSON Pointer reference in the schema document.
fn resolve_ref<'a>(root: &'a Value, reference: &str) -> Result<&'a Value, String> {
    if reference == "#" {
        return Ok(root);
    }
    let Some(rest) = reference.strip_prefix("#/") else {
        return Err(format!(
            "unsupported reference {reference:?}; only local '#/...' references are allowed"
        ));
    };
    let mut node = root;
    for part in rest.split('/') {
        let part = part.replace("~1", "/").replace("~0", "~");
        let Some(next) = node.as_object().and_then(|object| object.get(&part)) else {
            return Err(format!("reference {reference:?} does not resolve"));
        };
        node = next;
    }
    if node.is_object() {
        Ok(node)
    } else {
        Err(format!(
            "reference {reference:?} does not name a schema object"
        ))
    }
}

fn matches(instance: &Value, schema: &Value, root: &Value) -> bool {
    let mut faults = Vec::new();
    validate(instance, schema, root, "", &mut faults);
    faults.is_empty()
}

/// The `oneOf` branch whose `kind` constant equals the instance's kind.
fn discriminated_branch<'a>(
    instance: &Value,
    branches: &'a [Value],
    root: &'a Value,
) -> Option<&'a Value> {
    let kind = instance.as_object()?.get("kind")?;
    for branch in branches {
        let target = if let Some(reference) = branch.get("$ref").and_then(Value::as_str) {
            match resolve_ref(root, reference) {
                Ok(target) => target,
                Err(_) => continue,
            }
        } else {
            branch
        };
        let Some(kind_schema) = target.get("properties").and_then(|p| p.get("kind")) else {
            continue;
        };
        if kind_schema.get("const") == Some(kind) {
            return Some(target);
        }
    }
    None
}

// The JSON Schema keyword dispatch. Each keyword check stays beside the others.
#[allow(clippy::too_many_lines)]
fn validate(instance: &Value, schema: &Value, root: &Value, path: &str, faults: &mut Vec<Fault>) {
    let Some(schema) = schema.as_object() else {
        faults.push(Fault {
            path: path.to_string(),
            message: "the schema is not an object".into(),
        });
        return;
    };
    if let Some(reference) = schema.get("$ref").and_then(Value::as_str) {
        match resolve_ref(root, reference) {
            Ok(target) => validate(instance, target, root, path, faults),
            Err(err) => {
                faults.push(Fault {
                    path: join(path, "$ref"),
                    message: err,
                });
                return;
            }
        }
    }
    if let Some(expected) = schema.get("type") {
        let names: Vec<&str> = match expected {
            Value::String(name) => vec![name.as_str()],
            Value::Array(names) => names.iter().filter_map(Value::as_str).collect(),
            _ => Vec::new(),
        };
        let mut ok = false;
        for name in names {
            match type_matches(instance, name) {
                Ok(true) => {
                    ok = true;
                    break;
                }
                Ok(false) => {}
                Err(err) => {
                    faults.push(Fault {
                        path: join(path, "type"),
                        message: err,
                    });
                    return;
                }
            }
        }
        if !ok {
            faults.push(Fault {
                path: path.to_string(),
                message: format!("expected type {expected}, got {}", json_type(instance)),
            });
            return;
        }
    }
    if let Some(constant) = schema.get("const") {
        if !json_equal(instance, constant) {
            faults.push(Fault {
                path: path.to_string(),
                message: format!("expected {constant}, got {instance}"),
            });
        }
    }
    if let Some(Value::Array(values)) = schema.get("enum") {
        if !values.iter().any(|value| json_equal(instance, value)) {
            faults.push(Fault {
                path: path.to_string(),
                message: format!("expected one of {values:?}, got {instance}"),
            });
        }
    }
    if let Some(object) = instance.as_object() {
        if let Some(Value::Array(required)) = schema.get("required") {
            for key in required.iter().filter_map(Value::as_str) {
                if !object.contains_key(key) {
                    faults.push(Fault {
                        path: join(path, key),
                        message: "required property is missing".into(),
                    });
                }
            }
        }
        let properties = schema.get("properties").and_then(Value::as_object);
        let additional = schema.get("additionalProperties");
        for (key, value) in object {
            if let Some(property) = properties.and_then(|properties| properties.get(key)) {
                validate(value, property, root, &join(path, key), faults);
            } else if let Some(additional) = additional {
                match additional {
                    Value::Object(_) => validate(value, additional, root, &join(path, key), faults),
                    Value::Bool(false) => faults.push(Fault {
                        path: join(path, key),
                        message: "additional property is not allowed".into(),
                    }),
                    _ => {}
                }
            }
        }
    }
    if let Some(array) = instance.as_array() {
        if let Some(minimum) = schema.get("minItems").and_then(Value::as_u64) {
            if (array.len() as u64) < minimum {
                faults.push(Fault {
                    path: path.to_string(),
                    message: format!("expected at least {minimum} items, got {}", array.len()),
                });
            }
        }
        if let Some(maximum) = schema.get("maxItems").and_then(Value::as_u64) {
            if (array.len() as u64) > maximum {
                faults.push(Fault {
                    path: path.to_string(),
                    message: format!("expected at most {maximum} items, got {}", array.len()),
                });
            }
        }
        if schema.get("uniqueItems").and_then(Value::as_bool) == Some(true) {
            let mut seen: std::collections::BTreeMap<String, usize> =
                std::collections::BTreeMap::new();
            for (index, value) in array.iter().enumerate() {
                let key = canonical_json(value);
                if let Some(first) = seen.get(&key) {
                    faults.push(Fault {
                        path: join(path, index),
                        message: format!("duplicate item; the first is at {}", join(path, *first)),
                    });
                } else {
                    seen.insert(key, index);
                }
            }
        }
        if let Some(items) = schema.get("items") {
            if items.is_object() {
                for (index, value) in array.iter().enumerate() {
                    validate(value, items, root, &join(path, index), faults);
                }
            }
        }
    }
    if let Some(string) = instance.as_str() {
        let length = string.chars().count();
        if let Some(minimum) = schema.get("minLength").and_then(Value::as_u64) {
            if (length as u64) < minimum {
                faults.push(Fault {
                    path: path.to_string(),
                    message: format!("expected at least {minimum} characters"),
                });
            }
        }
        if let Some(maximum) = schema.get("maxLength").and_then(Value::as_u64) {
            if (length as u64) > maximum {
                faults.push(Fault {
                    path: path.to_string(),
                    message: format!("expected at most {maximum} characters"),
                });
            }
        }
        if let Some(pattern) = schema.get("pattern").and_then(Value::as_str) {
            match Regex::new(pattern) {
                Ok(regex) => {
                    if !regex.is_match(string) {
                        faults.push(Fault {
                            path: path.to_string(),
                            message: format!("does not match the pattern {pattern:?}"),
                        });
                    }
                }
                Err(err) => faults.push(Fault {
                    path: join(path, "pattern"),
                    message: format!("invalid regular expression: {err}"),
                }),
            }
        }
    }
    if let Some(number) = instance.as_f64() {
        if !instance.is_boolean() {
            if let Some(minimum) = schema.get("minimum").and_then(Value::as_f64) {
                if number < minimum {
                    faults.push(Fault {
                        path: path.to_string(),
                        message: format!("expected at least {minimum}, got {instance}"),
                    });
                }
            }
            if let Some(maximum) = schema.get("maximum").and_then(Value::as_f64) {
                if number > maximum {
                    faults.push(Fault {
                        path: path.to_string(),
                        message: format!("expected at most {maximum}, got {instance}"),
                    });
                }
            }
        }
    }
    if let Some(Value::Array(subs)) = schema.get("allOf") {
        for sub in subs {
            validate(instance, sub, root, path, faults);
        }
    }
    if let Some(Value::Array(subs)) = schema.get("anyOf") {
        if !subs.iter().any(|sub| matches(instance, sub, root)) {
            faults.push(Fault {
                path: path.to_string(),
                message: "does not match any alternative".into(),
            });
        }
    }
    if let Some(Value::Array(branches)) = schema.get("oneOf") {
        let matched = branches
            .iter()
            .filter(|branch| matches(instance, branch, root))
            .count();
        if matched > 1 {
            faults.push(Fault {
                path: path.to_string(),
                message: "matches more than one variant".into(),
            });
        } else if matched == 0 {
            if let Some(branch) = discriminated_branch(instance, branches, root) {
                validate(instance, branch, root, path, faults);
            } else {
                faults.push(Fault {
                    path: path.to_string(),
                    message: "does not match any variant".into(),
                });
            }
        }
    }
    if let Some(excluded) = schema.get("not") {
        if matches(instance, excluded, root) {
            faults.push(Fault {
                path: path.to_string(),
                message: "must not match the excluded schema".into(),
            });
        }
    }
}

fn canonical_json(value: &Value) -> String {
    match value {
        Value::Object(object) => {
            let mut keys: Vec<&String> = object.keys().collect();
            keys.sort();
            let mut out = String::from("{");
            for (index, key) in keys.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                out.push_str(&serde_json::to_string(key).unwrap_or_default());
                out.push(':');
                out.push_str(&canonical_json(&object[*key]));
            }
            out.push('}');
            out
        }
        Value::Array(array) => format!(
            "[{}]",
            array
                .iter()
                .map(canonical_json)
                .collect::<Vec<_>>()
                .join(",")
        ),
        other => serde_json::to_string(other).unwrap_or_default(),
    }
}

// The schema walker checks every subschema position in one place.
#[allow(clippy::too_many_lines)]
fn walk_schema(node: &Value, root: &Value, path: &str, faults: &mut Vec<Fault>) {
    let Some(object) = node.as_object() else {
        faults.push(Fault {
            path: path.to_string(),
            message: "a schema must be a JSON object".into(),
        });
        return;
    };
    if let Some(reference) = object.get("$ref") {
        match reference.as_str() {
            Some(reference) if reference.starts_with("#/") => {
                if let Err(err) = resolve_ref(root, reference) {
                    faults.push(Fault {
                        path: join(path, "$ref"),
                        message: err,
                    });
                }
            }
            _ => faults.push(Fault {
                path: join(path, "$ref"),
                message: "only local '#/...' references are allowed".into(),
            }),
        }
    }
    if let Some(expected) = object.get("type") {
        let names: Vec<&str> = match expected {
            Value::String(name) => vec![name.as_str()],
            Value::Array(names) => names.iter().filter_map(Value::as_str).collect(),
            _ => Vec::new(),
        };
        for name in names {
            if !SCHEMA_TYPES.contains(&name) {
                faults.push(Fault {
                    path: join(path, "type"),
                    message: format!("unknown type {name:?}"),
                });
            }
        }
    }
    if let Some(required) = object.get("required") {
        match required {
            Value::Array(keys) if keys.iter().all(Value::is_string) => {
                if let Some(properties) = object.get("properties").and_then(Value::as_object) {
                    for key in keys.iter().filter_map(Value::as_str) {
                        if !properties.contains_key(key) {
                            faults.push(Fault {
                                path: join(path, "required"),
                                message: format!("{key:?} is required but not in properties"),
                            });
                        }
                    }
                }
            }
            _ => faults.push(Fault {
                path: join(path, "required"),
                message: "required must be an array of strings".into(),
            }),
        }
    }
    if let Some(pattern) = object.get("pattern").and_then(Value::as_str) {
        if let Err(err) = Regex::new(pattern) {
            faults.push(Fault {
                path: join(path, "pattern"),
                message: format!("invalid regular expression: {err}"),
            });
        }
    }
    for key in ["minimum", "maximum"] {
        if let Some(value) = object.get(key) {
            if !value.is_number() {
                faults.push(Fault {
                    path: join(path, key),
                    message: "must be a number".into(),
                });
            }
        }
    }
    if let Some(properties) = object.get("properties").and_then(Value::as_object) {
        for (key, sub) in properties {
            walk_schema(sub, root, &join(&join(path, "properties"), key), faults);
        }
    }
    if let Some(items) = object.get("items") {
        if items.is_object() {
            walk_schema(items, root, &join(path, "items"), faults);
        }
    }
    if let Some(additional) = object.get("additionalProperties") {
        if additional.is_object() {
            walk_schema(
                additional,
                root,
                &join(path, "additionalProperties"),
                faults,
            );
        }
    }
    for key in ["oneOf", "anyOf", "allOf"] {
        if let Some(Value::Array(subs)) = object.get(key) {
            for (index, sub) in subs.iter().enumerate() {
                walk_schema(sub, root, &join(&join(path, key), index), faults);
            }
        }
    }
    if let Some(excluded) = object.get("not") {
        if excluded.is_object() {
            walk_schema(excluded, root, &join(path, "not"), faults);
        }
    }
    if let Some(defs) = object.get("$defs").and_then(Value::as_object) {
        for (key, sub) in defs {
            walk_schema(sub, root, &join(&join(path, "$defs"), key), faults);
        }
    }
}

fn schema_faults(schema: &Value) -> Vec<Fault> {
    let Some(object) = schema.as_object() else {
        return vec![Fault {
            path: String::new(),
            message: "the schema is not a JSON object".into(),
        }];
    };
    let mut faults = Vec::new();
    if object.get("$schema").and_then(Value::as_str) != Some(DRAFT) {
        faults.push(Fault {
            path: "/$schema".into(),
            message: format!("expected {DRAFT:?}"),
        });
    }
    if object.get("type").and_then(Value::as_str) != Some("object") {
        faults.push(Fault {
            path: "/type".into(),
            message: "the top level must be an object".into(),
        });
    }
    match object.get("required") {
        Some(Value::Array(required)) => {
            for key in ["manifest_version", "entries"] {
                if !required.iter().any(|value| value.as_str() == Some(key)) {
                    faults.push(Fault {
                        path: "/required".into(),
                        message: format!("the top level must require {key:?}"),
                    });
                }
            }
        }
        _ => faults.push(Fault {
            path: "/required".into(),
            message: "the top level must list the required fields".into(),
        }),
    }
    if object
        .get("$defs")
        .and_then(Value::as_object)
        .is_none_or(serde_json::Map::is_empty)
    {
        faults.push(Fault {
            path: "/$defs".into(),
            message: "the shared subschemas must live in $defs".into(),
        });
    }
    walk_schema(schema, schema, "", &mut faults);
    faults
}

fn semantic_faults(document: &Value) -> Vec<Fault> {
    let mut faults = Vec::new();
    let Some(entries) = document.get("entries").and_then(Value::as_array) else {
        return faults;
    };
    let mut seen: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
    for (index, entry) in entries.iter().enumerate() {
        let Some(entry) = entry.as_object() else {
            continue;
        };
        if let Some(name) = entry.get("name").and_then(Value::as_str) {
            if let Some(first) = seen.get(name) {
                faults.push(Fault {
                    path: format!("/entries/{index}/name"),
                    message: format!(
                        "duplicate name {name:?}; the first is at /entries/{first}/name"
                    ),
                });
            } else {
                seen.insert(name, index);
            }
        }
        if let Some(kind) = entry.get("source").and_then(|source| source.get("kind")) {
            if !kind
                .as_str()
                .is_some_and(|kind| SOURCE_KINDS.contains(&kind))
            {
                faults.push(Fault {
                    path: format!("/entries/{index}/source/kind"),
                    message: format!("unknown source kind {kind}"),
                });
            }
        }
        if let Some(kind) = entry.get("deploy").and_then(|deploy| deploy.get("kind")) {
            if !kind
                .as_str()
                .is_some_and(|kind| DEPLOY_KINDS.contains(&kind))
            {
                faults.push(Fault {
                    path: format!("/entries/{index}/deploy/kind"),
                    message: format!("unknown deploy kind {kind}"),
                });
            }
        }
    }
    faults
}

fn manifest_faults(document: &Value, schema: &Value) -> Vec<Fault> {
    let mut faults = Vec::new();
    validate(document, schema, schema, "", &mut faults);
    faults.extend(semantic_faults(document));
    faults
}

fn read_json(path: &Path) -> Result<Value, String> {
    let text = fs::read_to_string(path).map_err(|err| err.to_string())?;
    serde_json::from_str(&text).map_err(|err| err.to_string())
}

fn json_files(directory: &Path) -> Result<Vec<PathBuf>, TaskError> {
    if !directory.is_dir() {
        return Ok(Vec::new());
    }
    let mut files = Vec::new();
    for entry in fs::read_dir(directory).map_err(TaskError::operation)? {
        let entry = entry.map_err(TaskError::operation)?;
        let path = entry.path();
        if path.extension().and_then(|extension| extension.to_str()) == Some("json") {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

fn relative(path: &Path, root: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .display()
        .to_string()
}

fn check_schema(root: &Path) -> Result<bool, TaskError> {
    let spec_dir = root.join(SPEC_DIR);
    let schema_path = spec_dir.join("manifest.schema.json");
    let schema = match read_json(&schema_path) {
        Ok(schema) => schema,
        Err(err) => {
            report(&format!(
                "{}: cannot read the schema: {err}",
                schema_path.display()
            ));
            return Ok(false);
        }
    };
    let mut problems = Vec::new();
    let faults = schema_faults(&schema);
    if faults.is_empty() {
        println!("manifest.schema.json: ok");
    } else {
        problems.extend(
            faults
                .iter()
                .map(|fault| format!("manifest.schema.json: {}", fault.show())),
        );
    }
    for fixture in json_files(&spec_dir.join("fixtures/valid"))? {
        let name = relative(&fixture, &spec_dir);
        match read_json(&fixture) {
            Ok(document) => {
                let faults = manifest_faults(&document, &schema);
                if faults.is_empty() {
                    println!("{name}: ok");
                } else {
                    problems.extend(
                        faults
                            .iter()
                            .map(|fault| format!("{name}: {}", fault.show())),
                    );
                }
            }
            Err(err) => problems.push(format!("{name}: cannot read JSON: {err}")),
        }
    }
    for fixture in json_files(&spec_dir.join("fixtures/invalid"))? {
        let name = relative(&fixture, &spec_dir);
        let file_name = fixture
            .file_name()
            .and_then(|file_name| file_name.to_str())
            .unwrap_or_default();
        let document = match read_json(&fixture) {
            Ok(document) => document,
            Err(err) => {
                problems.push(format!("{name}: cannot read JSON: {err}"));
                continue;
            }
        };
        let faults = manifest_faults(&document, &schema);
        let expected = EXPECTED_INVALID
            .iter()
            .find(|(expected_name, _, _)| *expected_name == file_name);
        match expected {
            None => {
                if let Some(first) = faults.first() {
                    problems.push(format!(
                        "{name}: rejected at {}, but EXPECTED_INVALID has no path for it",
                        first.path_or_root()
                    ));
                } else {
                    problems.push(format!("{name}: accepted, but it is in the invalid set"));
                }
            }
            Some((_, expected_path, code)) => {
                if faults.iter().any(|fault| fault.path == *expected_path) {
                    println!("{name}: rejected at {expected_path} ({code})");
                } else if faults.is_empty() {
                    problems.push(format!(
                        "{name}: accepted, but the contract rejects it ({code} at {expected_path})"
                    ));
                } else {
                    let observed: BTreeSet<&str> = faults.iter().map(Fault::path_or_root).collect();
                    problems.push(format!(
                        "{name}: rejected at {}, but the expected path is {expected_path} ({code})",
                        observed.into_iter().collect::<Vec<_>>().join(", ")
                    ));
                }
            }
        }
    }
    for problem in &problems {
        report(problem);
    }
    if problems.is_empty() {
        println!("all manifests match the contract");
        Ok(true)
    } else {
        println!("{} manifest contract problem(s)", problems.len());
        Ok(false)
    }
}

fn sha256_file(path: &Path) -> Result<String, TaskError> {
    let mut file = fs::File::open(path).map_err(TaskError::operation)?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; 64 * 1024];
    loop {
        let read = file.read(&mut buffer).map_err(TaskError::operation)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hex::encode(hasher.finalize()))
}

fn files_recursive(directory: &Path) -> Result<Vec<PathBuf>, TaskError> {
    let mut files = Vec::new();
    let mut stack = vec![directory.to_path_buf()];
    while let Some(current) = stack.pop() {
        for entry in fs::read_dir(&current).map_err(TaskError::operation)? {
            let entry = entry.map_err(TaskError::operation)?;
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else {
                files.push(path);
            }
        }
    }
    files.sort();
    Ok(files)
}

fn check_copies(root: &Path) -> Result<bool, TaskError> {
    let spec_dir = root.join(SPEC_DIR);
    let mut faults = Vec::new();
    for (label, consumer) in CONSUMERS {
        let consumer_dir = root.join(consumer);
        if !consumer_dir.is_dir() {
            println!("{label}: no copies yet ({consumer})");
            continue;
        }
        for copy in files_recursive(&consumer_dir)? {
            let inside = copy.strip_prefix(&consumer_dir).unwrap_or(&copy);
            let candidates = [
                spec_dir.join(inside),
                spec_dir.join("fixtures").join(inside),
            ];
            let Some(canonical) = candidates.iter().find(|candidate| candidate.is_file()) else {
                faults.push(format!(
                    "{label}: {} has no canonical file (looked for {} and {})",
                    relative(&copy, root),
                    relative(&candidates[0], root),
                    relative(&candidates[1], root)
                ));
                continue;
            };
            let copy_hash = sha256_file(&copy)?;
            let canonical_hash = sha256_file(canonical)?;
            if copy_hash != canonical_hash {
                faults.push(format!(
                    "{label}: {} drifted from {} (sha256 {copy_hash} != {canonical_hash})",
                    relative(&copy, root),
                    relative(canonical, root)
                ));
            }
        }
    }
    for fault in &faults {
        report(fault);
    }
    if faults.is_empty() {
        println!("every consumer copy matches the canonical file");
        Ok(true)
    } else {
        Ok(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use tempfile::tempdir;

    fn write(path: &Path, value: &Value) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, serde_json::to_string_pretty(value).unwrap()).unwrap();
    }

    #[test]
    fn json_equal_keeps_bool_and_number_apart() {
        assert!(!json_equal(&Value::Bool(true), &json!(1)));
        assert!(json_equal(&json!(1), &json!(1.0)));
    }

    #[test]
    fn integer_accepts_an_integral_float() {
        assert!(type_matches(&json!(1.0), "integer").unwrap());
        assert!(!type_matches(&json!(1.5), "integer").unwrap());
    }

    #[test]
    fn schema_and_fixtures_are_checked() {
        let directory = tempdir().unwrap();
        let spec = directory.path().join(SPEC_DIR);
        let schema = json!({
            "$schema": DRAFT,
            "type": "object",
            "required": ["manifest_version", "entries"],
            "properties": {
                "manifest_version": {"type": "integer", "const": 3},
                "entries": {"type": "array", "items": {"type": "object"}}
            },
            "$defs": {"entry": {"type": "object"}}
        });
        write(&spec.join("manifest.schema.json"), &schema);
        write(
            &spec.join("fixtures/valid/complete.json"),
            &json!({"manifest_version": 3, "entries": []}),
        );
        write(
            &spec.join("fixtures/invalid/v3-version-2.json"),
            &json!({"manifest_version": 2, "entries": []}),
        );
        assert!(check_schema(directory.path()).unwrap());
    }

    fn real_root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    #[test]
    fn the_real_manifest_contract_passes() {
        let root = real_root();
        assert!(check_schema(&root).unwrap());
        assert!(check_copies(&root).unwrap());
    }

    #[test]
    fn documented_defaults_are_in_the_schema() {
        let root = real_root();
        let schema = read_json(&root.join(SPEC_DIR).join("manifest.schema.json")).unwrap();
        let definitions = schema["$defs"].as_object().unwrap();
        let expected = [
            ("deploySystemd", "args", json!([])),
            ("deploySystemd", "env", json!({})),
            ("deploySystemd", "user", json!("ewe")),
            ("deploySystemd", "restart", json!("on-failure")),
            ("deployDocker", "ports", json!([])),
            ("deployDocker", "env", json!({})),
            ("deployDocker", "volumes", json!([])),
            ("deployDocker", "restart", json!("unless-stopped")),
            ("proxy", "weight", json!(1)),
            ("proxyRoute", "path_prefix", json!("/")),
            ("probeTiming", "period_secs", json!(10)),
            ("probeTiming", "timeout_secs", json!(1)),
            ("probeTiming", "failure_threshold", json!(3)),
            ("probeTiming", "success_threshold", json!(1)),
            ("probeTiming", "initial_delay_secs", json!(0)),
        ];
        for (definition, field, value) in expected {
            assert_eq!(
                definitions[definition]["properties"][field]["default"], value,
                "{definition}.{field}"
            );
        }
    }

    #[test]
    fn copies_are_compared() {
        let directory = tempdir().unwrap();
        let spec = directory.path().join(SPEC_DIR);
        write(
            &spec.join("fixtures/valid/complete.json"),
            &json!({"manifest_version": 3, "entries": []}),
        );
        let consumer = directory.path().join(CONSUMERS[0].1);
        write(
            &consumer.join("valid/complete.json"),
            &json!({"manifest_version": 3, "entries": []}),
        );
        assert!(check_copies(directory.path()).unwrap());
        fs::write(consumer.join("valid/complete.json"), "{}").unwrap();
        assert!(!check_copies(directory.path()).unwrap());
    }
}
