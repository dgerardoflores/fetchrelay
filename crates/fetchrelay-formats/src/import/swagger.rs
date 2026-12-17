//! OpenAPI 3 and Swagger 2 imports. Local references are resolved against the
//! document; external references are left untouched and reported as warnings.

use serde_json::Value;

use fetchrelay_core::domain::{
    collection::{Collection, SavedRequest},
    environment::AppEnvironment,
    group::{Group, ImportedCollection},
    request::{
        ApiKeyLocation, AuthType, BodyType, FormField, FormFieldType, HttpMethod, KeyValue,
        sync_url_from_params,
    },
};

use super::{ImportOutcome, yaml};

const MAX_DEPTH: usize = 24;
const METHODS: [&str; 8] = [
    "get", "post", "put", "patch", "delete", "head", "options", "trace",
];

pub fn import(input: &str) -> Result<ImportOutcome, String> {
    let doc = parse_spec(input).map_err(|e| format!("Not a valid OpenAPI/Swagger file: {e}"))?;
    if !doc.is_object() {
        return Err("Not a valid OpenAPI/Swagger JSON or YAML object".into());
    }
    let oas3 = if doc.get("openapi").is_some() {
        true
    } else if doc.get("swagger").is_some() {
        false
    } else {
        return Err("not an OpenAPI or Swagger spec (missing 'openapi' or 'swagger' key)".into());
    };
    let title = doc
        .get("info")
        .and_then(|v| v.get("title"))
        .and_then(Value::as_str)
        .unwrap_or("Imported API");
    let paths = doc
        .get("paths")
        .and_then(Value::as_object)
        .ok_or("missing 'paths'")?;
    let collection = Collection::new(title.to_owned());
    let mut outcome = ImportOutcome::default();
    warn_references(&doc, &doc, &mut outcome.warnings);
    let servers = if oas3 {
        server_urls(&doc, &doc)
    } else {
        swagger_servers(&doc)
    };
    // Include path- and operation-level alternatives in the generated
    // environments as well as top-level servers.
    let local_count = if oas3 {
        paths
            .values()
            .map(|item| {
                let item = deref(&doc, item);
                let path_count = server_urls(&doc, item).len();
                METHODS
                    .iter()
                    .filter_map(|method| item.get(*method))
                    .map(|op| server_urls(&doc, deref(&doc, op)).len())
                    .chain(std::iter::once(path_count))
                    .max()
                    .unwrap_or(0)
            })
            .max()
            .unwrap_or(0)
    } else {
        0
    };
    let variants = servers.len().max(local_count);
    let use_environment = !servers.is_empty() || local_count > 1;
    if use_environment {
        for index in 0..variants {
            let server = servers.get(index).or_else(|| servers.first());
            let label = if servers.len() > 1 {
                server.map_or_else(
                    || format!("Server {}", index + 1),
                    |(label, _)| label.clone(),
                )
            } else {
                format!("Server {}", index + 1)
            };
            let url = server.map_or_else(String::new, |(_, url)| url.clone());
            outcome.environments.push(AppEnvironment {
                id: uuid::Uuid::new_v4().to_string(),
                name: format!("{title} - {label} ({})", index + 1),
                variables: [("baseUrl".to_owned(), url)].into_iter().collect(),
                is_active: false,
            });
        }
    }
    let base = servers.first().map_or("", |(_, url)| url.as_str());
    let mut groups = Vec::<Group>::new();
    let mut requests = Vec::new();
    for (path, raw_item) in paths {
        let item = deref(&doc, raw_item);
        for method in METHODS {
            let Some(op) = item.get(method) else { continue };
            let op = deref(&doc, op);
            let label = format!("{} {path}", method.to_uppercase());
            let name = op
                .get("summary")
                .or_else(|| op.get("operationId"))
                .and_then(Value::as_str)
                .map_or_else(|| label.clone(), str::to_owned);
            let mut req = SavedRequest::new_in(collection.id.clone(), name);
            req.method = method.parse().unwrap_or_else(|_| {
                outcome.warnings.push(format!(
                    "{label} uses a method FetchRelay can't send, so it was imported as GET"
                ));
                HttpMethod::Get
            });
            req.sort_order = requests.len() as i64;
            let folders = folder_names(path, op);
            let mut parent = collection.id.clone();
            let mut parent_is_collection = true;
            for folder in folders {
                let group = if let Some(g) = groups
                    .iter()
                    .find(|g| g.parent_id == parent && g.name == folder)
                {
                    g.clone()
                } else {
                    let g = Group::new(
                        parent.clone(),
                        parent_is_collection,
                        folder,
                        groups.len() as i64,
                    );
                    groups.push(g.clone());
                    g
                };
                parent = group.id;
                parent_is_collection = false;
            }
            if !parent_is_collection {
                req.group_id = Some(parent);
            }
            let params = parameters(&doc, item, op);
            let local_servers = if oas3 {
                if op.get("servers").is_some() {
                    server_urls(&doc, op)
                } else {
                    server_urls(&doc, item)
                }
            } else {
                Vec::new()
            };
            let base_url = if local_servers.len() > 1 && use_environment {
                let key = format!("server_{}", requests.len() + 1);
                for (index, env) in outcome.environments.iter_mut().enumerate() {
                    let url = &local_servers.get(index).unwrap_or(&local_servers[0]).1;
                    env.variables.insert(key.clone(), url.clone());
                }
                format!("{{{{{key}}}}}")
            } else if let Some((_, url)) = local_servers.first() {
                url.clone()
            } else if use_environment {
                "{{baseUrl}}".to_owned()
            } else {
                base.to_owned()
            };
            let mut path = path.clone();
            for p in &params {
                let Some(name) = p.get("name").and_then(Value::as_str) else {
                    continue;
                };
                match p.get("in").and_then(Value::as_str) {
                    Some("path") => {
                        let value = parameter_value(&doc, p);
                        let replacement = if value.is_empty() {
                            format!("{{{{{name}}}}}")
                        } else {
                            value
                        };
                        path = path.replace(&format!("{{{name}}}"), &replacement);
                    }
                    Some("query" | "header") => {
                        let row = KeyValue {
                            id: uuid::Uuid::new_v4().to_string(),
                            key: name.to_owned(),
                            value: parameter_value(&doc, p),
                            enabled: p.get("required").and_then(Value::as_bool).unwrap_or(false),
                        };
                        if p["in"] == "query" {
                            req.params.push(row);
                        } else {
                            req.headers.push(row);
                        }
                    }
                    Some("body") if !oas3 => {
                        if let Some(schema) = p.get("schema") {
                            req.body = pretty(&sample(&doc, schema, 0));
                            req.body_type = BodyType::Json;
                        }
                    }
                    Some("formData") if !oas3 => {
                        let mut field = form_field(name, &parameter_value(&doc, p));
                        if p.get("type").and_then(Value::as_str) == Some("file") {
                            field.field_type = FormFieldType::File;
                            field.enabled =
                                p.get("required").and_then(Value::as_bool).unwrap_or(false);
                        }
                        req.form_data_fields.push(field);
                        req.body_type = BodyType::FormData;
                    }
                    _ => {}
                }
            }
            req.url = sync_url_from_params(
                &format!("{}{}", base_url.trim_end_matches('/'), path),
                &req.params,
            );
            if oas3 {
                request_body(&doc, op, &mut req, &mut outcome.warnings, &label);
            } else if req.body_type == BodyType::FormData
                && op
                    .get("consumes")
                    .or_else(|| doc.get("consumes"))
                    .and_then(Value::as_array)
                    .is_some_and(|types| {
                        types
                            .iter()
                            .any(|v| v.as_str() == Some("multipart/form-data"))
                    })
            {
                mark_multipart(&mut req);
            }
            auth(&doc, op, oas3, &mut req, &mut outcome.warnings, &label);
            if let Some(id) = op.get("operationId").and_then(Value::as_str) {
                outcome.operation_ids.insert(req.id.clone(), id.to_owned());
            }
            requests.push(req);
        }
    }
    outcome.collections.push(ImportedCollection::from_parts(
        collection, &groups, &requests,
    ));
    Ok(outcome)
}

fn parse_spec(input: &str) -> Result<Value, String> {
    match serde_json::from_str(input) {
        Ok(v) => Ok(v),
        Err(e) if input.trim_start().starts_with(['{', '[']) => Err(format!("Not valid JSON: {e}")),
        Err(_) => yaml::to_json(input).map_err(|e| format!("Not JSON or YAML: {e}")),
    }
}

/// Follow local JSON pointers, with a bound for cyclic references.
fn deref<'a>(doc: &'a Value, mut v: &'a Value) -> &'a Value {
    for _ in 0..MAX_DEPTH {
        let Some(reference) = v.get("$ref").and_then(Value::as_str) else {
            break;
        };
        let Some(pointer) = reference.strip_prefix('#') else {
            break;
        };
        let Some(next) = doc.pointer(pointer) else {
            break;
        };
        v = next;
    }
    v
}

fn warn_references(doc: &Value, v: &Value, warnings: &mut Vec<String>) {
    if let Some(r) = v.get("$ref").and_then(Value::as_str) {
        if !r
            .strip_prefix('#')
            .is_some_and(|p| doc.pointer(p).is_some())
        {
            let warning = format!("OpenAPI reference cannot be resolved: {r}");
            if !warnings.contains(&warning) {
                warnings.push(warning);
            }
        }
    }
    match v {
        Value::Object(map) => {
            for child in map.values() {
                warn_references(doc, child, warnings);
            }
        }
        Value::Array(array) => {
            for child in array {
                warn_references(doc, child, warnings);
            }
        }
        _ => {}
    }
}

fn server_urls(doc: &Value, obj: &Value) -> Vec<(String, String)> {
    obj.get("servers")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|server| {
            let server = deref(doc, server);
            let mut url = server.get("url")?.as_str()?.to_owned();
            if let Some(vars) = server.get("variables").and_then(Value::as_object) {
                for (key, var) in vars {
                    if let Some(default) = var.get("default") {
                        url = url.replace(&format!("{{{key}}}"), &value_string(default));
                    }
                }
            }
            let url = if url == "/" {
                url
            } else {
                url.trim_end_matches('/').to_owned()
            };
            let label = server
                .get("description")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .unwrap_or(&url)
                .to_owned();
            Some((label, url))
        })
        .collect()
}

fn swagger_servers(doc: &Value) -> Vec<(String, String)> {
    let Some(host) = doc.get("host").and_then(Value::as_str) else {
        return Vec::new();
    };
    let base = doc.get("basePath").and_then(Value::as_str).unwrap_or("");
    let schemes: Vec<&str> = doc
        .get("schemes")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_str).collect())
        .unwrap_or_else(|| vec!["https"]);
    schemes
        .into_iter()
        .map(|scheme| {
            let url = format!("{scheme}://{host}{base}")
                .trim_end_matches('/')
                .to_owned();
            (url.clone(), url)
        })
        .collect()
}

fn folder_names(path: &str, op: &Value) -> Vec<String> {
    if let Some(tag) = op
        .get("tags")
        .and_then(Value::as_array)
        .and_then(|tags| tags.iter().find_map(Value::as_str))
    {
        return vec![tag.to_owned()];
    }
    path.split('/')
        .filter(|s| !s.is_empty() && !s.starts_with('{'))
        .map(str::to_owned)
        .collect()
}

/// Operation parameters override path parameters with the same location and name.
fn parameters<'a>(doc: &'a Value, item: &'a Value, op: &'a Value) -> Vec<&'a Value> {
    let mut result: Vec<&Value> = Vec::new();
    for owner in [item, op] {
        for raw in owner
            .get("parameters")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let p = deref(doc, raw);
            let key = (
                p.get("in").and_then(Value::as_str),
                p.get("name").and_then(Value::as_str),
            );
            if let Some(index) = result.iter().position(|v| {
                (
                    v.get("in").and_then(Value::as_str),
                    v.get("name").and_then(Value::as_str),
                ) == key
            }) {
                result[index] = p;
            } else {
                result.push(p);
            }
        }
    }
    result
}

fn value_string(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        _ => v.to_string(),
    }
}

fn parameter_value(doc: &Value, p: &Value) -> String {
    let schema = p.get("schema").map(|v| deref(doc, v));
    p.get("example")
        .or_else(|| schema.and_then(|s| s.get("example")))
        .or_else(|| schema.and_then(|s| s.get("default")))
        .or_else(|| {
            schema
                .and_then(|s| s.get("enum"))
                .and_then(Value::as_array)
                .and_then(|a| a.first())
        })
        .or_else(|| p.get("default"))
        .map(value_string)
        .unwrap_or_default()
}

fn pretty(v: &Value) -> String {
    serde_json::to_string_pretty(v).expect("JSON value")
}

fn sample(doc: &Value, raw: &Value, depth: usize) -> Value {
    let mut budget = 10_000;
    sample_bounded(doc, raw, depth, &mut budget)
}

fn sample_bounded(doc: &Value, raw: &Value, depth: usize, budget: &mut usize) -> Value {
    if depth >= MAX_DEPTH || *budget == 0 {
        return Value::Null;
    }
    *budget -= 1;
    let s = deref(doc, raw);
    if let Some(v) = s
        .get("example")
        .or_else(|| s.get("default"))
        .or_else(|| s.get("const"))
        .or_else(|| {
            s.get("enum")
                .and_then(Value::as_array)
                .and_then(|a| a.first())
        })
    {
        return v.clone();
    }
    if let Some(parts) = s.get("allOf").and_then(Value::as_array) {
        let mut merged = serde_json::Map::new();
        for part in parts {
            if let Value::Object(fields) = sample_bounded(doc, part, depth + 1, budget) {
                merged.extend(fields);
            }
        }
        if let Some(fields) = s.get("properties").and_then(Value::as_object) {
            for (k, v) in fields {
                merged.insert(k.clone(), sample_bounded(doc, v, depth + 1, budget));
            }
        }
        return Value::Object(merged);
    }
    if let Some(first) = s
        .get("oneOf")
        .or_else(|| s.get("anyOf"))
        .and_then(Value::as_array)
        .and_then(|a| a.first())
    {
        return sample_bounded(doc, first, depth + 1, budget);
    }
    match s.get("type").and_then(Value::as_str) {
        Some("object") | None if s.get("properties").is_some() => {
            let mut fields = serde_json::Map::new();
            for (key, value) in s
                .get("properties")
                .and_then(Value::as_object)
                .into_iter()
                .flatten()
            {
                fields.insert(key.clone(), sample_bounded(doc, value, depth + 1, budget));
            }
            Value::Object(fields)
        }
        Some("object") => Value::Object(serde_json::Map::new()),
        Some("array") => Value::Array(
            s.get("items")
                .map(|v| sample_bounded(doc, v, depth + 1, budget))
                .into_iter()
                .collect(),
        ),
        Some("string") => Value::String("string".into()),
        Some("integer" | "number") => Value::from(0),
        Some("boolean") => Value::Bool(false),
        _ => Value::Null,
    }
}

fn form_field(name: &str, value: &str) -> FormField {
    FormField {
        description: String::new(),
        id: uuid::Uuid::new_v4().to_string(),
        key: name.to_owned(),
        value: value.to_owned(),
        field_type: FormFieldType::Text,
        enabled: true,
        file_name: None,
        file_data: None,
        mime_type: None,
    }
}

fn request_body(
    doc: &Value,
    op: &Value,
    req: &mut SavedRequest,
    warnings: &mut Vec<String>,
    label: &str,
) {
    let Some(body) = op.get("requestBody").map(|v| deref(doc, v)) else {
        return;
    };
    let Some(content) = body.get("content").and_then(Value::as_object) else {
        return;
    };
    let media = content
        .get("application/json")
        .map(|v| ("application/json", v))
        .or_else(|| {
            content
                .iter()
                .find(|(k, _)| k.ends_with("+json"))
                .map(|(k, v)| (k.as_str(), v))
        })
        .or_else(|| content.iter().next().map(|(k, v)| (k.as_str(), v)));
    let Some((kind, media)) = media else { return };
    let schema = media.get("schema").map(|s| deref(doc, s));
    let example = media
        .get("example")
        .or_else(|| {
            media
                .get("examples")
                .and_then(Value::as_object)
                .and_then(|m| m.values().next())
                .map(|v| deref(doc, v))
                .and_then(|v| v.get("value"))
        })
        .cloned()
        .or_else(|| schema.map(|s| sample(doc, s, 0)));
    if matches!(
        kind,
        "multipart/form-data" | "application/x-www-form-urlencoded"
    ) {
        if let Some(fields) = example.as_ref().and_then(Value::as_object) {
            let properties = schema
                .and_then(|s| s.get("properties"))
                .and_then(Value::as_object);
            let required = schema
                .and_then(|s| s.get("required"))
                .and_then(Value::as_array);
            req.form_data_fields = fields
                .iter()
                .map(|(key, value)| {
                    let mut field = form_field(key, &value_string(value));
                    let property = properties.and_then(|p| p.get(key)).map(|p| deref(doc, p));
                    if kind == "multipart/form-data"
                        && property
                            .and_then(|p| p.get("format"))
                            .and_then(Value::as_str)
                            == Some("binary")
                    {
                        field.field_type = FormFieldType::File;
                        field.value.clear();
                        field.enabled =
                            required.is_some_and(|r| r.iter().any(|v| v.as_str() == Some(key)));
                    }
                    field
                })
                .collect();
            req.body_type = BodyType::FormData;
            if kind == "multipart/form-data" {
                mark_multipart(req);
            }
        }
    } else if kind == "application/json" || kind.ends_with("+json") || kind == "*/*" {
        if let Some(v) = example {
            req.body = pretty(&v);
            req.body_type = BodyType::Json;
        }
    } else if kind.starts_with("text/") || kind.contains("xml") {
        if let Some(v) = example {
            req.body = value_string(&v);
            req.body_type = BodyType::Text;
        }
    } else {
        warnings.push(format!(
            "{label} has unsupported request content type {kind}"
        ));
    }
}

fn mark_multipart(req: &mut SavedRequest) {
    if !req
        .headers
        .iter()
        .any(|h| h.key.eq_ignore_ascii_case("content-type"))
    {
        req.headers.push(KeyValue {
            id: uuid::Uuid::new_v4().to_string(),
            key: "Content-Type".into(),
            value: "multipart/form-data".into(),
            enabled: true,
        });
    }
}

fn auth(
    doc: &Value,
    op: &Value,
    oas3: bool,
    req: &mut SavedRequest,
    warnings: &mut Vec<String>,
    label: &str,
) {
    let Some(requirements) = op
        .get("security")
        .or_else(|| doc.get("security"))
        .and_then(Value::as_array)
    else {
        return;
    };
    if requirements
        .iter()
        .any(|v| v.as_object().is_some_and(serde_json::Map::is_empty))
    {
        return;
    }
    let schemes = if oas3 {
        doc.pointer("/components/securitySchemes")
    } else {
        doc.get("securityDefinitions")
    };
    for requirement in requirements {
        let Some(fields) = requirement.as_object() else {
            continue;
        };
        if fields.len() != 1 {
            continue;
        }
        let Some((name, _)) = fields.iter().next() else {
            continue;
        };
        let Some(scheme) = schemes.and_then(|s| s.get(name)).map(|s| deref(doc, s)) else {
            continue;
        };
        let kind = scheme.get("type").and_then(Value::as_str).unwrap_or("");
        let http = scheme.get("scheme").and_then(Value::as_str).unwrap_or("");
        if kind == "basic" || (kind == "http" && http.eq_ignore_ascii_case("basic")) {
            req.auth_type = AuthType::Basic;
            req.basic_user = "{{username}}".into();
            req.basic_pass = "{{password}}".into();
            return;
        }
        if kind == "http" && http.eq_ignore_ascii_case("bearer") {
            req.auth_type = AuthType::Bearer;
            req.bearer_token = "{{token}}".into();
            return;
        }
        if kind == "apiKey" {
            if let Some(key) = scheme.get("name").and_then(Value::as_str) {
                let location = scheme.get("in").and_then(Value::as_str).unwrap_or("");
                if matches!(location, "header" | "query") {
                    req.auth_type = AuthType::ApiKey;
                    req.api_key_name = key.to_owned();
                    req.api_key_value = "{{api_key}}".into();
                    req.api_key_location = if location == "query" {
                        ApiKeyLocation::Query
                    } else {
                        ApiKeyLocation::Header
                    };
                    return;
                }
            }
        }
    }
    if !requirements.is_empty() {
        warnings.push(format!("{label} uses an unsupported security requirement"));
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    fn import(input: &str) -> Result<Vec<ImportedCollection>, String> {
        super::import(input).map(|outcome| outcome.collections)
    }

    #[test]
    fn unsupported_methods_import_as_get_with_a_warning() {
        let spec = r#"{"openapi": "3.0.0", "info": {"title": "T"},
            "paths": {"/debug": {"trace": {"summary": "Trace it"}}}}"#;
        let outcome = super::import(spec).unwrap();
        assert_eq!(
            outcome.collections[0].all_requests()[0].method,
            HttpMethod::Get
        );
        assert_eq!(
            outcome.warnings,
            ["TRACE /debug uses a method FetchRelay can't send, so it was imported as GET"]
        );
    }

    #[test]
    fn operation_ids_are_kept_by_request_id() {
        let spec = r#"{"openapi": "3.0.0", "info": {"title": "T"}, "paths": {
            "/pets": {"get": {"operationId": "listPets", "summary": "List"}, "post": {}}}}"#;
        let outcome = super::import(spec).unwrap();
        let requests = outcome.collections[0].all_requests();
        assert_eq!(requests.len(), 2);
        let ids: Vec<(&str, &str)> = outcome
            .operation_ids
            .iter()
            .map(|(id, op)| (id.as_str(), op.as_str()))
            .collect();
        assert_eq!(ids, [(requests[0].id.as_str(), "listPets")]);
    }

    #[test]
    fn real_petstore_oas3() {
        let spec = include_str!("../../tests/fixtures/petstore-oas3.json");
        let result = import(spec);
        assert!(result.is_ok(), "OAS3 Petstore failed: {:?}", result.err());
        let data = result.unwrap();
        assert_eq!(data[0].collection.name, "Swagger Petstore");
        assert!(
            data[0].all_requests().len() >= 2,
            "expected >= 2 requests, got {}",
            data[0].all_requests().len()
        );
        assert!(
            data[0]
                .all_requests()
                .iter()
                .any(|r| r.method.as_str() == "GET"
                    && r.url.contains("{{baseUrl}}")
                    && r.url.contains("/pets"))
        );
        assert!(
            super::import(spec).unwrap().environments[0].variables["baseUrl"]
                .contains("petstore.swagger.io")
        );
    }

    #[test]
    fn real_openapi_generator_sample() {
        let spec = include_str!("../../tests/fixtures/storefront-oas3.json");
        let result = import(spec);
        assert!(result.is_ok(), "Storefront OAS3 failed: {:?}", result.err());
        let data = result.unwrap();
        assert_eq!(data[0].collection.name, "E-commerce API");
        assert!(
            data[0].all_requests().len() >= 3,
            "expected >= 3 endpoints, got {}",
            data[0].all_requests().len()
        );
    }

    #[test]
    fn real_petstore_swagger2() {
        let spec = include_str!("../../tests/fixtures/petstore-swagger2.json");
        let result = super::import(spec);
        assert!(
            result.is_ok(),
            "Swagger 2 Petstore failed: {:?}",
            result.err()
        );
        let outcome = result.unwrap();
        let data = &outcome.collections;
        assert_eq!(data[0].collection.name, "Swagger Petstore");
        assert!(
            data[0].all_requests().len() > 10,
            "expected many endpoints, got {}",
            data[0].all_requests().len()
        );
        assert!(
            outcome
                .environments
                .iter()
                .any(|e| e.variables["baseUrl"].contains("petstore.swagger.io"))
        );
        assert!(
            data[0]
                .all_requests()
                .iter()
                .all(|r| r.url.starts_with("{{baseUrl}}"))
        );
    }

    #[test]
    fn single_server_uses_an_editable_environment() {
        let spec = r#"openapi: 3.0.3
info: { title: Example, version: "1" }
servers: [{ url: "https://api.example.com/v1" }]
paths:
  /items:
    get: { responses: { "200": { description: OK } } }
"#;
        let outcome = super::import(spec).unwrap();
        assert_eq!(outcome.environments.len(), 1);
        assert_eq!(
            outcome.environments[0].variables["baseUrl"],
            "https://api.example.com/v1"
        );
        assert_eq!(
            outcome.collections[0].all_requests()[0].url,
            "{{baseUrl}}/items"
        );
    }

    #[test]
    fn openapi_v3_simple() {
        let yaml = r#"
openapi: "3.0.0"
info:
  title: Pet Store
  version: "1.0"
paths:
  /pets:
    get:
      summary: List all pets
      parameters:
        - name: limit
          in: query
          schema:
            type: integer
      responses:
        "200":
          description: OK
    post:
      summary: Create a pet
      requestBody:
        content:
          application/json:
            schema:
              type: object
              properties:
                name:
                  type: string
                species:
                  type: string
      responses:
        "201":
          description: Created
  /pets/{id}:
    get:
      summary: Get pet by ID
      parameters:
        - name: id
          in: path
          required: true
          schema:
            type: string
      responses:
        "200":
          description: OK
"#;
        let result = import(yaml);
        assert!(result.is_ok(), "import failed: {:?}", result.err());
        let data = result.unwrap();
        assert_eq!(data.len(), 1);
        let ic = &data[0];
        let col = &ic.collection;
        let reqs = ic.all_requests();
        assert_eq!(col.name, "Pet Store");
        assert_eq!(reqs.len(), 3);
        let list = reqs.iter().find(|r| r.name == "List all pets").unwrap();
        let create = reqs.iter().find(|r| r.name == "Create a pet").unwrap();
        let get = reqs.iter().find(|r| r.name == "Get pet by ID").unwrap();
        assert_eq!(list.method.as_str(), "GET");
        assert_eq!(create.body_type, BodyType::Json);
        assert!(create.body.contains("name"));
        assert!(get.url.contains("/pets/{{id}}"));
    }

    #[test]
    fn swagger_v2_simple() {
        let json = r#"{
  "swagger": "2.0",
  "info": { "title": "User API", "version": "1.0" },
  "host": "api.example.com",
  "basePath": "/v1",
  "paths": {
    "/users": {
      "get": {
        "summary": "List users",
        "parameters": [
          { "name": "page", "in": "query", "type": "integer", "required": false }
        ],
        "responses": { "200": { "description": "OK" } }
      }
    }
  }
}"#;
        let result = import(json);
        assert!(result.is_ok(), "import failed: {:?}", result.err());
        let data = result.unwrap();
        assert_eq!(data.len(), 1);
        let ic = &data[0];
        let col = &ic.collection;
        let reqs = ic.all_requests();
        assert_eq!(col.name, "User API");
        assert_eq!(reqs.len(), 1);
        assert!(reqs[0].url.starts_with("{{baseUrl}}/users"));
        assert_eq!(
            super::import(json).unwrap().environments[0].variables["baseUrl"],
            "https://api.example.com/v1"
        );
    }

    #[test]
    fn resolves_refs_parameters_bodies_servers_and_security() {
        let spec = r##"
openapi: 3.0.3
info: { title: Inventory, version: "1" }
servers:
  - { url: "https://{region}.example.com/v1", variables: { region: { default: eu } } }
  - { url: "https://staging.example.com/v1", description: Staging }
security: [{ bearer: [] }]
paths:
  /items/{id}:
    parameters:
      - { $ref: "#/components/parameters/Id" }
      - { $ref: "#/components/parameters/Limit" }
      - { $ref: "#/components/parameters/Trace" }
    post:
      summary: Update item
      tags: [Inventory]
      parameters:
        - { name: limit, in: query, required: true, schema: { default: 5 } }
        - { name: search, in: query, schema: { default: test } }
      requestBody: { $ref: "#/components/requestBodies/Item" }
    get:
      summary: Read item
      security: []
      servers: [{ url: "https://read.example.com" }]
components:
  parameters:
    Id: { name: id, in: path, required: true, schema: { type: string } }
    Limit: { name: limit, in: query, schema: { default: 10 } }
    Trace: { name: X-Trace, in: header, required: true, schema: { default: abc } }
  requestBodies:
    Item:
      content:
        application/json:
          schema: { $ref: "#/components/schemas/Item" }
  schemas:
    Item:
      allOf:
        - { type: object, properties: { name: { type: string, example: Pencil } } }
        - { type: object, properties: { color: { type: string, enum: [blue, red] } } }
  securitySchemes:
    bearer: { type: http, scheme: bearer }
"##;
        let result = super::import(spec).unwrap();
        assert!(result.warnings.is_empty(), "{:?}", result.warnings);
        assert_eq!(result.environments.len(), 2);
        assert_eq!(
            result.environments[0].variables["baseUrl"],
            "https://eu.example.com/v1"
        );
        let collection = &result.collections[0];
        assert!(collection.groups.iter().any(|g| g.name == "Inventory"));
        let requests = collection.all_requests();
        let update = requests.iter().find(|r| r.name == "Update item").unwrap();
        assert!(update.url.starts_with("{{baseUrl}}/items/{{id}}"));
        assert!(update.url.contains("limit=5"));
        assert_eq!(update.params.len(), 2);
        assert!(
            !update
                .params
                .iter()
                .find(|p| p.key == "search")
                .unwrap()
                .enabled
        );
        assert_eq!(update.headers[0].key, "X-Trace");
        assert_eq!(update.auth_type, AuthType::Bearer);
        let body: Value = serde_json::from_str(&update.body).unwrap();
        assert_eq!(body["name"], "Pencil");
        assert_eq!(body["color"], "blue");
        let read = requests.iter().find(|r| r.name == "Read item").unwrap();
        assert!(
            read.url
                .starts_with("https://read.example.com/items/{{id}}")
        );
        assert_eq!(read.auth_type, AuthType::None);
    }

    #[test]
    fn multipart_preserves_file_fields_and_media_type() {
        let spec = r##"{"openapi":"3.0.3","paths":{"/upload":{"post":{"requestBody":{"content":{
            "multipart/form-data":{"schema":{"type":"object","required":["file"],"properties":{
                "file":{"type":"string","format":"binary"},"label":{"type":"string","example":"demo"}
            }}}
        }}}}}}"##;
        let outcome = super::import(spec).unwrap();
        let request = outcome.collections[0].all_requests()[0];
        assert_eq!(request.body_type, BodyType::FormData);
        assert!(
            request
                .headers
                .iter()
                .any(|h| h.key == "Content-Type" && h.value == "multipart/form-data")
        );
        let file = request
            .form_data_fields
            .iter()
            .find(|f| f.key == "file")
            .unwrap();
        assert_eq!(file.field_type, FormFieldType::File);
        assert!(file.enabled);
    }

    #[test]
    fn keeps_path_and_operation_server_alternatives() {
        let spec = r##"{"openapi":"3.0.3","info":{"title":"API"},
            "servers":[{"url":"https://root.example"}],
            "paths":{"/items":{"servers":[{"url":"https://one.example"},{"url":"https://two.example"}],
            "get":{"summary":"List"},"post":{"summary":"Create","servers":[{"url":"https://three.example"},{"url":"https://four.example"}]}}}}"##;
        let outcome = super::import(spec).unwrap();
        assert_eq!(outcome.environments.len(), 2);
        let requests = outcome.collections[0].all_requests();
        for request in requests {
            let key = request
                .url
                .strip_prefix("{{")
                .unwrap()
                .split_once("}}")
                .unwrap()
                .0;
            let expected = if request.name == "List" {
                "https://two.example"
            } else {
                "https://four.example"
            };
            assert_eq!(outcome.environments[1].variables[key], expected);
        }
    }

    #[test]
    fn unresolved_and_cyclic_refs_do_not_recurse_forever() {
        let spec = r##"{"openapi":"3.0.0","paths":{"/a/b":{"post":{"requestBody":{"content":{"application/json":{"schema":{"$ref":"#/components/schemas/Loop"}}}}}}},"components":{"schemas":{"Loop":{"type":"object","properties":{"child":{"$ref":"#/components/schemas/Loop"},"other":{"$ref":"external.yaml#/Thing"}}}}}}"##;
        let result = super::import(spec).unwrap();
        assert_eq!(result.collections[0].all_groups().len(), 2);
        assert_eq!(result.warnings.len(), 1);
        assert!(result.warnings[0].contains("external.yaml"));
        assert!(
            serde_json::from_str::<Value>(&result.collections[0].all_requests()[0].body).is_ok()
        );
    }

    #[test]
    fn rejects_invalid_json() {
        let err = import("not json").unwrap_err();
        assert!(err.contains("JSON") || err.contains("YAML"));
    }
}
