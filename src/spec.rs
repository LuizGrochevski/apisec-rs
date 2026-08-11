use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueryParam {
    pub name: String,
    pub required: bool,
    pub schema: Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Endpoint {
    pub path: String,
    pub method: String,
    pub requires_auth: bool,
    pub path_params: Vec<String>,
    pub query_params: Vec<QueryParam>,
    pub request_body_schema: Option<Value>,
}

pub async fn load_spec(source: &str) -> Result<Value> {
    let raw_text = if source.starts_with("http://") || source.starts_with("https://") {
        reqwest::get(source)
            .await
            .context("failed to fetch spec from URL")?
            .text()
            .await
            .context("failed to read spec response body")?
    } else {
        std::fs::read_to_string(source)
            .with_context(|| format!("failed to read spec file at {}", source))?
    };

    parse_raw(&raw_text)
}

fn parse_raw(raw_text: &str) -> Result<Value> {
    if let Ok(json) = serde_json::from_str::<Value>(raw_text) {
        return Ok(json);
    }
    let yaml: Value =
        serde_yaml::from_str(raw_text).context("spec is neither valid JSON nor valid YAML")?;
    Ok(yaml)
}

pub fn parse_endpoints(spec: &Value) -> Result<Vec<Endpoint>> {
    let paths = spec
        .get("paths")
        .and_then(|p| p.as_object())
        .context("spec has no 'paths' object")?;

    let global_security_present = spec
        .get("security")
        .and_then(|s| s.as_array())
        .map(|arr| !arr.is_empty())
        .unwrap_or(false);

    let http_methods = ["get", "post", "put", "delete", "patch", "options", "head"];
    let mut endpoints = Vec::new();

    for (path, path_item) in paths {
        let path_item = match path_item.as_object() {
            Some(obj) => obj,
            None => continue,
        };

        let path_level_path_params = extract_path_params(path_item.get("parameters"));
        let path_level_query_params = extract_query_params(path_item.get("parameters"));

        for method in http_methods {
            if let Some(operation) = path_item.get(method) {
                let requires_auth = match operation.get("security") {
                    Some(sec_arr) => sec_arr
                        .as_array()
                        .map(|arr| !arr.is_empty())
                        .unwrap_or(false),
                    None => global_security_present,
                };

                let mut path_params = path_level_path_params.clone();
                for p in extract_path_params(operation.get("parameters")) {
                    if !path_params.contains(&p) {
                        path_params.push(p);
                    }
                }

                let mut query_params = path_level_query_params.clone();
                for qp in extract_query_params(operation.get("parameters")) {
                    if let Some(existing) = query_params.iter_mut().find(|e| e.name == qp.name) {
                        *existing = qp;
                    } else {
                        query_params.push(qp);
                    }
                }

                let request_body_schema = operation
                    .get("requestBody")
                    .and_then(|rb| rb.get("content"))
                    .and_then(|c| c.get("application/json"))
                    .and_then(|aj| aj.get("schema"))
                    .cloned();

                endpoints.push(Endpoint {
                    path: path.clone(),
                    method: method.to_uppercase(),
                    requires_auth,
                    path_params,
                    query_params,
                    request_body_schema,
                });
            }
        }
    }

    if endpoints.is_empty() {
        bail!("no endpoints found in spec");
    }

    Ok(endpoints)
}

fn extract_path_params(parameters: Option<&Value>) -> Vec<String> {
    let mut names = Vec::new();
    if let Some(params) = parameters.and_then(|p| p.as_array()) {
        for p in params {
            if p.get("in").and_then(|i| i.as_str()) == Some("path") {
                if let Some(name) = p.get("name").and_then(|n| n.as_str()) {
                    names.push(name.to_string());
                }
            }
        }
    }
    names
}

fn extract_query_params(parameters: Option<&Value>) -> Vec<QueryParam> {
    let mut result = Vec::new();
    if let Some(params) = parameters.and_then(|p| p.as_array()) {
        for p in params {
            if p.get("in").and_then(|i| i.as_str()) == Some("query") {
                if let Some(name) = p.get("name").and_then(|n| n.as_str()) {
                    let required = p.get("required").and_then(|r| r.as_bool()).unwrap_or(false);
                    let schema = p.get("schema").cloned().unwrap_or(Value::Null);
                    result.push(QueryParam {
                        name: name.to_string(),
                        required,
                        schema,
                    });
                }
            }
        }
    }
    result
}

pub fn substitute_path_params(path: &str, params: &[String]) -> String {
    let mut result = path.to_string();
    for name in params {
        let placeholder = format!("{{{}}}", name);
        let dummy = if name.to_lowercase().contains("id") {
            "1"
        } else {
            "test"
        };
        result = result.replace(&placeholder, dummy);
    }
    result
}

/// Builds a query string containing only the REQUIRED query params, each
/// filled with a minimal valid value (enum's first option, or a type-based
/// dummy). Optional params are left out to keep the request minimal.
pub fn build_query_string(spec: &Value, query_params: &[QueryParam]) -> String {
    let pairs: Vec<String> = query_params
        .iter()
        .filter(|q| q.required)
        .map(|q| {
            let value = generate_example_body(spec, &q.schema);
            format!("{}={}", q.name, value_to_query_string(&value))
        })
        .collect();
    pairs.join("&")
}

fn value_to_query_string(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Array(arr) => arr.first().map(value_to_query_string).unwrap_or_default(),
        _ => "test".to_string(),
    }
}

fn resolve_ref(spec: &Value, schema: &Value, depth: usize) -> Value {
    if depth > 8 {
        return Value::Null;
    }
    if let Some(ref_path) = schema.get("$ref").and_then(|r| r.as_str()) {
        let parts: Vec<&str> = ref_path.trim_start_matches("#/").split('/').collect();
        let mut cur = spec;
        for part in parts {
            match cur.get(part) {
                Some(v) => cur = v,
                None => return Value::Null,
            }
        }
        return resolve_ref(spec, cur, depth + 1);
    }
    schema.clone()
}

pub fn generate_example_body(spec: &Value, schema: &Value) -> Value {
    generate_example_inner(spec, schema, 0)
}

fn generate_example_inner(spec: &Value, schema: &Value, depth: usize) -> Value {
    if depth > 6 {
        return Value::Null;
    }

    let resolved = resolve_ref(spec, schema, 0);

    if let Some(example) = resolved.get("example") {
        return example.clone();
    }

    let schema_type = resolved.get("type").and_then(|t| t.as_str());

    if schema_type == Some("object")
        || (schema_type.is_none() && resolved.get("properties").is_some())
    {
        let mut obj = serde_json::Map::new();
        if let Some(props) = resolved.get("properties").and_then(|p| p.as_object()) {
            let required: Vec<String> = resolved
                .get("required")
                .and_then(|r| r.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|v| v.as_str().map(String::from))
                        .collect()
                })
                .unwrap_or_default();

            for (key, prop_schema) in props {
                if required.is_empty() || required.contains(key) {
                    obj.insert(
                        key.clone(),
                        generate_example_inner(spec, prop_schema, depth + 1),
                    );
                }
            }
        }
        return Value::Object(obj);
    }

    match schema_type {
        Some("array") => {
            let item_schema = resolved.get("items").cloned().unwrap_or(Value::Null);
            Value::Array(vec![generate_example_inner(spec, &item_schema, depth + 1)])
        }
        Some("string") => {
            if let Some(enum_vals) = resolved.get("enum").and_then(|e| e.as_array()) {
                enum_vals
                    .first()
                    .cloned()
                    .unwrap_or_else(|| Value::String("test".into()))
            } else {
                Value::String("test".into())
            }
        }
        Some("integer") | Some("number") => Value::Number(1.into()),
        Some("boolean") => Value::Bool(true),
        _ => Value::String("test".into()),
    }
}
