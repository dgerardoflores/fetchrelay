use iced::Task;
use rustman_core::store::Change;

use crate::app::AppState;
use crate::message::Message;
use crate::state::variables::{self, Editor, Scope, VariableMsg};

pub(super) fn handle(state: &mut AppState, msg: VariableMsg) -> Task<Message> {
    match msg {
        VariableMsg::Open(scope) => {
            let rows = match &scope {
                Scope::Global => state.script_globals.clone(),
                Scope::Collection(id) => state.collections.iter().find(|c| &c.id == id)
                    .map(|c| c.variables.iter().map(|(k,v)| (k.clone(),v.clone())).collect()).unwrap_or_default(),
                Scope::Environment(id) => state.environments.iter().find(|e| &e.id == id)
                    .map(|e| e.variables.iter().map(|(k,v)| (k.clone(),v.clone())).collect()).unwrap_or_default(),
            };
            let mut rows = rows;
            rows.sort_by(|a,b| a.0.cmp(&b.0));
            state.variable_editor = Some(Editor { scope, rows, reveal: false, error: None });
            state.chrome.open_menu = None;
        }
        VariableMsg::Close => state.variable_editor = None,
        VariableMsg::Add => if let Some(e) = &mut state.variable_editor { e.rows.push((String::new(), String::new())); },
        VariableMsg::Remove(i) => if let Some(e) = &mut state.variable_editor && i < e.rows.len() { e.rows.remove(i); },
        VariableMsg::Key(i, value) => if let Some(e) = &mut state.variable_editor && let Some(row) = e.rows.get_mut(i) {
            row.0 = value; e.error = None;
        },
        VariableMsg::Value(i, value) => if let Some(e) = &mut state.variable_editor && let Some(row) = e.rows.get_mut(i) {
            row.1 = value; e.error = None;
        },
        VariableMsg::Reveal => if let Some(e) = &mut state.variable_editor { e.reveal = !e.reveal; },
        VariableMsg::Save => {
            let Some(editor) = &mut state.variable_editor else { return Task::none() };
            let mut rows = Vec::new();
            for (key, value) in &editor.rows {
                let key = key.trim();
                if key.is_empty() { continue; }
                if rows.iter().any(|(k, _): &(String, String)| k == key) {
                    editor.error = Some(format!("Duplicate variable: {key}"));
                    return Task::none();
                }
                rows.push((key.to_owned(), value.clone()));
            }
            let scope = editor.scope.clone();
            let change = match scope {
                Scope::Global => {
                    state.script_globals = rows;
                    Some(Change::PutGlobals(state.script_globals.clone()))
                }
                Scope::Collection(id) => state.collections.iter_mut().find(|c| c.id == id).map(|c| {
                    c.variables = rows.into_iter().collect();
                    Change::PutCollection(c.clone())
                }),
                Scope::Environment(id) => state.environments.iter_mut().find(|e| e.id == id).map(|e| {
                    e.variables = rows.into_iter().collect();
                    Change::PutEnvironment(e.clone())
                }),
            };
            if let Some(change) = change {
                state.sidebar.sync_env_rows(&state.environments);
                state.write(vec![change]);
            }
            state.variable_editor = None;
        }
        VariableMsg::CompleteUrl(key) => {
            let tab = state.tabs.active_tab_mut();
            if let Some(url) = variables::complete(&tab.url, &key) {
                tab.set_url(url); tab.modified = true;
            }
        }
        VariableMsg::CompleteBody(key) => {
            let tab = state.tabs.active_tab_mut();
            if let Some(body) = variables::complete(&tab.body_editor.content(), &key) {
                tab.reset_body_editor(&body); tab.modified = true;
            }
        }
    }
    Task::none()
}
