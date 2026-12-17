//! Bounded HTTP requests for the Postman script sandbox.
use std::io::Read;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

const MAX_BODY: u64 = 10_000_000;

pub(super) fn send(config: &str) -> Value {
    match request(config) {
        Ok(response) => response,
        Err(error) => json!({"error": error}),
    }
}

fn request(config: &str) -> Result<Value, String> {
    let config: Value = serde_json::from_str(config).map_err(|e| e.to_string())?;
    let url = config.as_str()
        .or_else(|| config.get("url").and_then(Value::as_str))
        .or_else(|| config.get("url")?.get("raw")?.as_str())
        .ok_or("Expected a URL")?;
    let url = reqwest::Url::parse(url).map_err(|e| e.to_string())?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err("Only HTTP and HTTPS URLs are supported".into());
    }
    let method = config.get("method").and_then(Value::as_str).unwrap_or("GET");
    let method = reqwest::Method::from_bytes(method.as_bytes()).map_err(|e| e.to_string())?;
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(15))
        .redirect(reqwest::redirect::Policy::limited(5))
        .build().map_err(|e| e.to_string())?;
    let mut request = client.request(method, url);
    if let Some(headers) = config.get("header").or_else(|| config.get("headers")) {
        if let Some(map) = headers.as_object() {
            for (key, value) in map {
                if let Some(value) = value.as_str() { request = request.header(key, value); }
            }
        } else if let Some(list) = headers.as_array() {
            for header in list {
                if header.get("disabled").and_then(Value::as_bool).unwrap_or(false) { continue; }
                if let (Some(key), Some(value)) = (header.get("key").and_then(Value::as_str), header.get("value").and_then(Value::as_str)) {
                    request = request.header(key, value);
                }
            }
        }
    }
    if let Some(body) = config.get("body") {
        if let Some(raw) = body.as_str().or_else(|| body.get("raw").and_then(Value::as_str)) {
            request = request.body(raw.to_owned());
        } else if !body.is_null() {
            return Err("Only raw request bodies are supported".into());
        }
    }
    let started = Instant::now();
    let response = request.send().map_err(|e| e.to_string())?;
    let status = response.status();
    let headers: serde_json::Map<String, Value> = response.headers().iter()
        .filter_map(|(k,v)| Some((k.to_string(), Value::String(v.to_str().ok()?.to_owned()))))
        .collect();
    let mut bytes = Vec::new();
    response.take(MAX_BODY + 1).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    if bytes.len() as u64 > MAX_BODY { return Err("Response exceeds 10 MB".into()); }
    Ok(json!({
        "code": status.as_u16(), "status": status.canonical_reason().unwrap_or_default(),
        "headers": headers, "body": String::from_utf8_lossy(&bytes),
        "responseTime": started.elapsed().as_millis()
    }))
}
