#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use fetchrelay_core::{
    domain::{
        collection::{Collection, SavedRequest},
        environment::AppEnvironment,
        model::{Request, Scripts},
    },
    run::{Runner, SendOptions},
    script::ScriptScopes,
    store::{Change, WorkspaceStore},
};
use fetchrelay_http::{ReqwestTransport, TlsOptions, try_build_client};
use fetchrelay_store::{DataDirLock, SqliteStore};
use serde_json::{Value, json};
use std::sync::Mutex;
use tauri::State;

struct Backend {
    store: Mutex<SqliteStore>,
    _lock: DataDirLock,
    read_only: bool,
    transport: ReqwestTransport,
}

impl Backend {
    fn writable(&self) -> Result<(), String> {
        if self.read_only {
            Err("El espacio de trabajo está en modo de solo lectura.".into())
        } else {
            Ok(())
        }
    }
}

#[tauri::command]
fn workspace(state: State<'_, Backend>) -> Result<Value, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    let w = store.load_workspace().map_err(|e| e.to_string())?;
    Ok(
        json!({"collections":w.collections,"groups":w.groups,"requests":w.requests,
        "environments":w.environments,"globals":w.globals,"readOnly":state.read_only}),
    )
}

#[tauri::command]
fn new_request(collection_id: String) -> SavedRequest {
    SavedRequest::new_in(collection_id, "New Request".into())
}

#[tauri::command]
fn create_collection(name: String, state: State<'_, Backend>) -> Result<(), String> {
    state.writable()?;
    if name.trim().is_empty() {
        return Err("Nombre requerido".into());
    }
    state
        .store
        .lock()
        .map_err(|e| e.to_string())?
        .apply(&[Change::PutCollection(Collection::new(name.trim().into()))])
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn save_request(request: SavedRequest, state: State<'_, Backend>) -> Result<(), String> {
    state.writable()?;
    let mut store = state.store.lock().map_err(|e| e.to_string())?;
    let workspace = store.load_workspace().map_err(|e| e.to_string())?;
    if !workspace
        .collections
        .iter()
        .any(|c| c.id == request.collection_id)
    {
        return Err("Selecciona una colección existente.".into());
    }
    store
        .apply(&[Change::PutRequest(Box::new(request))])
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn select_environment(id: Option<String>, state: State<'_, Backend>) -> Result<(), String> {
    state.writable()?;
    state
        .store
        .lock()
        .map_err(|e| e.to_string())?
        .apply(&[Change::ActivateEnvironment { id }])
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn save_environment(environment: AppEnvironment, state: State<'_, Backend>) -> Result<(), String> {
    state.writable()?;
    state
        .store
        .lock()
        .map_err(|e| e.to_string())?
        .apply(&[Change::PutEnvironment(environment)])
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn save_variables(
    globals: Option<Vec<(String, String)>>,
    collection_id: Option<String>,
    variables: Vec<(String, String)>,
    state: State<'_, Backend>,
) -> Result<(), String> {
    state.writable()?;
    let mut store = state.store.lock().map_err(|e| e.to_string())?;
    let mut changes = Vec::new();
    if let Some(g) = globals {
        changes.push(Change::PutGlobals(g));
    }
    if let Some(id) = collection_id {
        let w = store.load_workspace().map_err(|e| e.to_string())?;
        let mut c = w
            .collections
            .into_iter()
            .find(|c| c.id == id)
            .ok_or("Colección inexistente")?;
        c.variables = variables;
        changes.push(Change::PutCollection(c));
    }
    store.apply(&changes).map_err(|e| e.to_string())
}

#[tauri::command]
async fn send_request(request: SavedRequest, state: State<'_, Backend>) -> Result<Value, String> {
    let (mut env, scopes) = {
        let store = state.store.lock().map_err(|e| e.to_string())?;
        let w = store.load_workspace().map_err(|e| e.to_string())?;
        let env = w.environments.into_iter().find(|e| e.is_active);
        let collection = w.collections.iter().find(|c| c.id == request.collection_id);
        let scopes = ScriptScopes {
            globals: w.globals,
            collection_available: collection.is_some(),
            collection: collection.map(|c| c.variables.clone()).unwrap_or_default(),
            data: Vec::new(),
        };
        (env, scopes)
    };
    let transport = state.transport.clone();
    let run = Runner::new(transport, SendOptions::default())
        .run_with_scopes(
            &fetchrelay_script::Engine,
            &Scripts::default(),
            Request::from(request),
            env.as_mut(),
            &scopes,
        )
        .await;
    if !state.read_only {
        let after = if run.tests.scopes.collection_available || !run.tests.scopes.globals.is_empty()
        {
            &run.tests.scopes
        } else {
            &run.pre_request.scopes
        };
        if after != &scopes || run.pre_request.env_changed || run.tests.env_changed {
            let mut store = state.store.lock().map_err(|e| e.to_string())?;
            let current = store.load_workspace().map_err(|e| e.to_string())?;
            fn merge(
                current: &mut Vec<(String, String)>,
                before: &[(String, String)],
                after: &[(String, String)],
            ) {
                for (key, _) in before {
                    if !after.iter().any(|(k, _)| k == key) {
                        current.retain(|(k, _)| k != key);
                    }
                }
                for (key, value) in after {
                    if before.iter().find(|(k, _)| k == key).map(|(_, v)| v) != Some(value) {
                        current.retain(|(k, _)| k != key);
                        current.push((key.clone(), value.clone()));
                    }
                }
            }
            let mut changes = Vec::new();
            if after.globals != scopes.globals {
                let mut globals = current.globals;
                merge(&mut globals, &scopes.globals, &after.globals);
                changes.push(Change::PutGlobals(globals));
            }
            if after.collection != scopes.collection {
                if let Some(mut c) = current
                    .collections
                    .into_iter()
                    .find(|c| c.id == run.request.collection_id.as_str())
                {
                    merge(&mut c.variables, &scopes.collection, &after.collection);
                    changes.push(Change::PutCollection(c));
                }
            }
            if (run.pre_request.env_changed || run.tests.env_changed) && env.is_some() {
                changes.push(Change::PutEnvironment(env.clone().unwrap()));
            }
            if !changes.is_empty() {
                store.apply(&changes).map_err(|e| e.to_string())?;
            }
        }
    }
    let tests: Vec<_> = run
        .tests
        .tests
        .iter()
        .map(|t| json!({"name":t.name,"passed":t.passed}))
        .collect();
    let logs: Vec<_> = run
        .pre_request
        .logs
        .iter()
        .chain(run.tests.logs.iter())
        .map(|l| &l.text)
        .collect();
    let error = run.pre_request.error.as_ref().or(run.tests.error.as_ref());
    Ok(json!({"response":run.response,"tests":tests,"logs":logs,"scriptError":error}))
}

fn main() {
    let data = fetchrelay_store::open_app_data(&fetchrelay_store::default_data_dir())
        .expect("Unable to open FetchRelay workspace");
    let backend = Backend {
        store: Mutex::new(SqliteStore::from_connection(data.conn)),
        _lock: data.lock,
        read_only: data.read_only.is_some(),
        transport: ReqwestTransport::new(
            try_build_client(TlsOptions::default()).expect("HTTP client"),
        ),
    };
    tauri::Builder::default()
        .manage(backend)
        .invoke_handler(tauri::generate_handler![
            workspace,
            new_request,
            create_collection,
            save_request,
            select_environment,
            save_environment,
            save_variables,
            send_request
        ])
        .run(tauri::generate_context!())
        .expect("Unable to start FetchRelay");
}
