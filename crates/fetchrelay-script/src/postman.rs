//! Postman JavaScript in an isolated QuickJS context.
use std::cell::Cell;
use std::rc::Rc;
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

use rquickjs::{CaughtError, Context, Function, Runtime, Value as JsValue};
use fetchrelay_core::script::{Effect, ScriptError, ScriptInput};
use serde_json::{Value, json};

use crate::http;

const CHAI: &str = include_str!("../vendor/chai/chai.js");
const BOOTSTRAP: &str = include_str!("postman.js");

pub(super) fn run(source: &str, input: ScriptInput) -> Result<Vec<Effect>, ScriptError> {
    let runtime = Runtime::new().map_err(error)?;
    runtime.set_memory_limit(64 * 1024 * 1024);
    runtime.set_max_stack_size(512 * 1024);
    let deadline = Arc::new(Mutex::new(Instant::now() + Duration::from_secs(3)));
    let interrupt = Arc::clone(&deadline);
    runtime.set_interrupt_handler(Some(Box::new(move || Instant::now() >= *interrupt.lock().unwrap_or_else(|e| e.into_inner()))));
    let context = Context::full(&runtime).map_err(error)?;
    let (tx, rx) = mpsc::channel::<(i32, Value)>();
    let next_id = Rc::new(Cell::new(0_i32));
    let response = input.response.map(|r| json!({"status": r.status, "body": r.body}));
    let input = json!({
        "env": input.env, "envAvailable": input.env_available, "locals": input.locals,
        "globals": input.scopes.globals, "collection": input.scopes.collection,
        "collectionAvailable": input.scopes.collection_available, "data": input.scopes.data,
        "headers": input.headers, "requestHeaders": input.request_headers,
        "body": input.body, "url": input.url, "response": response
    }).to_string();
    context.with(|ctx| {
        let result = (|| -> rquickjs::Result<()> {
            let start = Function::new(ctx.clone(), move |config: String| -> i32 {
                let id = next_id.get();
                if id >= 16 { return -1; }
                next_id.set(id + 1);
                let tx = tx.clone();
                if std::thread::Builder::new().name("postman-http".into()).spawn(move || {
                    let _ = tx.send((id, http::send(&config)));
                }).is_err() { return -1; }
                id
            })?;
            ctx.globals().set("__startRequest", start)?;
            ctx.globals().set("__input", input)?;
            ctx.eval::<JsValue, _>(CHAI)?;
            ctx.eval::<JsValue, _>(BOOTSTRAP)?;
            let script = format!("(async () => {{\n{source}\n}})().then(() => {{__scriptDone=true}}, e => {{__scriptDone=true; __scriptError=String(e && (e.stack || e.message) || e)}})");
            ctx.eval::<JsValue, _>(script)?;
            Ok(())
        })();
        result.map_err(|e| ScriptError::new(CaughtError::from_error(&ctx, e).to_string()))
    })?;
    let wall_deadline = Instant::now() + Duration::from_secs(30);
    loop {
        while runtime.execute_pending_job().map_err(error)? {
            if Instant::now() >= wall_deadline { return Err(ScriptError::new("Script deadline exceeded")); }
        }
        let state = context.with(|ctx| {
            ctx.eval::<String, _>("JSON.stringify({done:__scriptDone,error:__scriptError,pending:__pendingCount(),effects:__effects})")
                .map_err(|e| ScriptError::new(CaughtError::from_error(&ctx, e).to_string()))
        })?;
        let state: Value = serde_json::from_str(&state).map_err(error)?;
        if let Some(message) = state["error"].as_str() { return Err(ScriptError::new(message)); }
        if state["done"] == true && state["pending"] == 0 {
            let effects: Vec<Value> = serde_json::from_value(state["effects"].clone()).map_err(error)?;
            return effects.into_iter().map(decode).collect();
        }
        let remaining = wall_deadline.saturating_duration_since(Instant::now());
        let (id, result) = rx.recv_timeout(remaining)
            .map_err(|_| ScriptError::new("Script timed out or awaited an unresolved promise"))?;
        // Network waiting does not consume the JavaScript execution budget.
        *deadline.lock().unwrap_or_else(|e| e.into_inner()) = Instant::now() + Duration::from_secs(3);
        let completed = json!({"id": id, "result": result}).to_string();
        context.with(|ctx| {
            let result = (|| -> rquickjs::Result<()> {
                ctx.globals().set("__completed", completed)?;
                ctx.eval::<JsValue, _>("__completeRequest(JSON.parse(__completed))")?;
                Ok(())
            })();
            result.map_err(|e| ScriptError::new(CaughtError::from_error(&ctx, e).to_string()))
        })?;
    }
}

fn error(e: impl std::fmt::Display) -> ScriptError { ScriptError::new(e.to_string()) }

fn decode(value: Value) -> Result<Effect, ScriptError> {
    let field = |key: &str| value.get(key).and_then(Value::as_str).unwrap_or_default().to_owned();
    let name = field("name");
    let text = field("value");
    Ok(match field("kind").as_str() {
        "env_set" => Effect::SetEnv { name, value: text },
        "env_unset" => Effect::UnsetEnv { name },
        "global_set" => Effect::SetGlobal { name, value: text },
        "global_unset" => Effect::UnsetGlobal { name },
        "collection_set" => Effect::SetCollection { name, value: text },
        "collection_unset" => Effect::UnsetCollection { name },
        "local_set" => Effect::SetLocal { name, value: text },
        "local_unset" => Effect::UnsetLocal { name },
        "header" => Effect::SetHeader { name, value: text },
        "body" => Effect::SetBody(text),
        "test" => Effect::Test { name, passed: value["passed"].as_bool().unwrap_or(false) },
        "log" => Effect::Log(text),
        _ => return Err(ScriptError::new("Unknown script effect")),
    })
}
