//! A deliberately limited Postman sandbox API backed by an isolated QuickJS runtime.
use std::time::{Duration, Instant};

use rquickjs::{CaughtError, Context, Runtime, Value as JsValue};
use rustman_core::script::{Effect, ScriptError, ScriptInput};
use serde_json::{Value, json};

const BOOTSTRAP: &str = include_str!("postman.js");

pub(super) fn run(source: &str, input: ScriptInput) -> Result<Vec<Effect>, ScriptError> {
    let runtime = Runtime::new().map_err(|e| ScriptError::new(e.to_string()))?;
    runtime.set_memory_limit(32 * 1024 * 1024);
    runtime.set_max_stack_size(512 * 1024);
    let deadline = Instant::now() + Duration::from_secs(2);
    runtime.set_interrupt_handler(Some(Box::new(move || Instant::now() >= deadline)));
    let context = Context::full(&runtime).map_err(|e| ScriptError::new(e.to_string()))?;
    let response = input.response.map(|r| json!({"status": r.status, "body": r.body}));
    let input = json!({
        "env": input.env, "envAvailable": input.env_available, "locals": input.locals, "headers": input.headers,
        "requestHeaders": input.request_headers, "body": input.body, "url": input.url, "response": response
    }).to_string();
    let output = context.with(|ctx| {
        let result = (|| -> rquickjs::Result<String> {
            ctx.globals().set("__input", input)?;
            ctx.eval::<JsValue, _>(BOOTSTRAP)?;
            ctx.eval::<JsValue, _>(source)?;
            ctx.eval::<String, _>("JSON.stringify(__effects)")
        })();
        result.map_err(|e| ScriptError::new(CaughtError::from_error(&ctx, e).to_string()))
    })?;
    let values: Vec<Value> = serde_json::from_str(&output)
        .map_err(|e| ScriptError::new(format!("Invalid script effects: {e}")))?;
    values.into_iter().map(decode).collect()
}

fn decode(value: Value) -> Result<Effect, ScriptError> {
    let field = |key: &str| value.get(key).and_then(Value::as_str).unwrap_or_default().to_owned();
    let name = field("name");
    let text = field("value");
    Ok(match field("kind").as_str() {
        "env_set" => Effect::SetEnv { name, value: text },
        "env_unset" => Effect::UnsetEnv { name },
        "local_set" => Effect::SetLocal { name, value: text },
        "local_unset" => Effect::UnsetLocal { name },
        "header" => Effect::SetHeader { name, value: text },
        "body" => Effect::SetBody(text),
        "test" => Effect::Test { name, passed: value["passed"].as_bool().unwrap_or(false) },
        "log" => Effect::Log(text),
        _ => return Err(ScriptError::new("Unknown script effect")),
    })
}
