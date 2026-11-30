//! Convert Google Discovery records into the generator's canonical form.

use serde_json::{json, Map, Value};

pub(crate) fn canonical(spec: &Value) -> Result<Value, String> {
    let title = string(spec, "title").or_else(|_| string(spec, "name"))?;
    let version = string(spec, "version")?;
    let base = spec["baseUrl"].as_str().map_or_else(
        || {
            string(spec, "rootUrl").map(|root| {
                let service = spec["servicePath"].as_str().unwrap_or("");
                format!(
                    "{}/{}",
                    root.trim_end_matches('/'),
                    service.trim_matches('/')
                )
            })
        },
        |base| Ok(base.to_owned()),
    )?;
    let mut paths = Map::new();
    methods(spec, &mut paths)?;
    if paths.is_empty() {
        return Err("The Discovery document has no methods".into());
    }
    let schemas = spec["schemas"]
        .as_object()
        .ok_or("The Discovery document has no schemas")?;
    let schemas = schemas
        .iter()
        .map(|(name, value)| (name.clone(), schema(value)))
        .collect::<Map<_, _>>();
    Ok(json!({
        "openapi": "3.0.3",
        "info": {"title": title, "version": version, "description": spec["description"]},
        "servers": [{"url": base.trim_end_matches('/')}],
        "paths": paths,
        "components": {"schemas": schemas},
    }))
}

fn string<'a>(value: &'a Value, key: &str) -> Result<&'a str, String> {
    value[key]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| format!("The Discovery record has no {key}"))
}

fn methods(resource: &Value, paths: &mut Map<String, Value>) -> Result<(), String> {
    if let Some(entries) = resource["methods"].as_object() {
        for method in entries.values() {
            let id = string(method, "id")?;
            let wire_path = string(method, "path")?;
            let flat = method["flatPath"].as_str().unwrap_or(wire_path);
            let path = format!("/{}", flat.trim_start_matches('/'));
            let verb = string(method, "httpMethod")?.to_ascii_lowercase();
            let operation = operation(method, id, wire_path, flat)?;
            let item = paths.entry(path.clone()).or_insert_with(|| json!({}));
            let item = item.as_object_mut().expect("path entry is an object");
            if item.insert(verb.clone(), operation).is_some() {
                return Err(format!("Duplicate Discovery method {verb} {path}: {id}"));
            }
        }
    }
    if let Some(entries) = resource["resources"].as_object() {
        for resource in entries.values() {
            methods(resource, paths)?;
        }
    }
    Ok(())
}

fn placeholders(path: &str) -> impl Iterator<Item = &str> {
    path.split('{').skip(1).filter_map(|part| {
        part.split_once('}')
            .map(|(name, _)| name.trim_start_matches('+'))
    })
}

fn operation(method: &Value, id: &str, wire_path: &str, flat: &str) -> Result<Value, String> {
    let wire_parameters = placeholders(wire_path).collect::<Vec<_>>();
    let mut parameters = Vec::new();
    if let Some(params) = method["parameters"].as_object() {
        for (name, value) in params {
            let location = string(value, "location")?;
            if location == "path" && !placeholders(flat).any(|placeholder| placeholder == name) {
                continue;
            }
            let mut shape = schema(value);
            let shape_object = shape.as_object_mut().ok_or("Invalid parameter schema")?;
            shape_object.remove("location");
            shape_object.remove("description");
            shape_object.remove("repeated");
            if value["repeated"].as_bool() == Some(true) {
                shape = json!({"type": "array", "items": shape});
            }
            parameters.push(json!({
                "name": name, "in": location,
                "required": location == "path" || value["required"].as_bool().unwrap_or(false),
                "description": value["description"],
                "schema": shape,
            }));
        }
    }
    for name in placeholders(flat) {
        if !parameters
            .iter()
            .any(|parameter| parameter["name"].as_str() == Some(name))
        {
            parameters.push(
                json!({"name": name, "in": "path", "required": true, "schema": {"type": "string"}}),
            );
        }
    }
    let mut result = json!({
        "operationId": id, "summary": method["description"], "description": method["description"],
        "x-ewe-discovery-path": format!("/{}", wire_path.trim_start_matches('/')),
        "x-ewe-discovery-path-parameters": wire_parameters,
        "parameters": parameters, "responses": {"200": {"description": "Success"}},
    });
    if let Some(request) = method.get("request") {
        result["requestBody"] =
            json!({"required": true, "content": {"application/json": {"schema": schema(request)}}});
    }
    if let Some(response) = method.get("response") {
        result["responses"]["200"]["content"] =
            json!({"application/json": {"schema": schema(response)}});
    }
    Ok(result)
}

fn schema(value: &Value) -> Value {
    let Some(fields) = value.as_object() else {
        return value.clone();
    };
    let mut result = fields.clone();
    if let Some(Value::String(reference)) = result.get_mut("$ref") {
        if !reference.starts_with('#') {
            *reference = format!(
                "#/components/schemas/{}",
                reference.replace('~', "~0").replace('/', "~1")
            );
        }
    }
    if result.get("required").is_some_and(Value::is_boolean) {
        result.remove("required");
    }
    if let Some(properties) = fields.get("properties").and_then(Value::as_object) {
        let mut required = result
            .get("required")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let mut normalized = Map::new();
        for (name, value) in properties {
            if value["required"].as_bool() == Some(true) && !required.contains(&json!(name)) {
                required.push(json!(name));
            }
            normalized.insert(name.clone(), schema(value));
        }
        if !required.is_empty() {
            result.insert("required".into(), Value::Array(required));
        }
        result.insert("properties".into(), Value::Object(normalized));
    }
    for key in ["items", "additionalProperties"] {
        if let Some(value) = fields.get(key) {
            result.insert(key.into(), schema(value));
        }
    }
    Value::Object(result)
}
