use iced::Task;
use fetchrelay_core::store::Change;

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
        VariableMsg::Dismiss(body) => {
            state.completion_dismissed = variables::context(state, body).map(|context| (body, context));
        }
        VariableMsg::Move(body, direction) => {
            if let Some(context) = variables::context(state, body) {
                let count = variables::candidates(state, &context.prefix).len();
                if count > 0 {
                    state.completion_selected = (state.completion_selected.min(count - 1) as isize + direction as isize)
                        .rem_euclid(count as isize) as usize;
                }
            }
        }
        VariableMsg::CompleteUrl(key) => {
            let Some(context) = variables::context(state, false) else { return Task::none() };
            let tab = state.tabs.active_tab_mut();
            use iced::widget::text_editor::{Action, Cursor, Edit, Position};
            let start = Position { line: 0, column: context.range.start };
            let end = Position { line: 0, column: context.range.end };
            tab.url_editor.move_to(Cursor { position: end, selection: Some(start) });
            tab.url_editor.perform(Action::Edit(Edit::Paste(std::sync::Arc::new(variables::replacement(&key)))));
            let url = tab.url_editor.text();
            state.completion_selected = 0;
            return super::request::handle(state, crate::message::RequestMsg::UrlChanged(url));
        }
        VariableMsg::CompleteBody(key) => {
            let Some(context) = variables::context(state, true) else { return Task::none() };
            let tab = state.tabs.active_tab_mut();
            let content = tab.body_editor.content();
            let before = &content[..context.range.start];
            let line = before.bytes().filter(|b| *b == b'\n').count();
            let col = before.rsplit('\n').next().unwrap_or_default().chars().count();
            let len = content[context.range.clone()].chars().count();
            use iced_code_editor::{ArrowDirection, Message as EditorMessage};
            let _ = tab.body_editor.update(&EditorMessage::GotoPosition(line, col));
            for _ in 0..len {
                let _ = tab.body_editor.update(&EditorMessage::ArrowKey(ArrowDirection::Right, true));
            }
            state.completion_selected = 0;
            return super::request::handle(state, crate::message::RequestMsg::BodyEdited(
                EditorMessage::Paste(variables::replacement(&key))
            ));
        }
    }
    Task::none()
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::widget::text_editor::{Cursor, Position};

    #[test]
    fn url_completion_preserves_the_rest_and_updates_params() {
        let dir = crate::test_support::TempDir::new("variable-url");
        let mut state = crate::app::scratch_state(dir.path().to_path_buf());
        let tab = state.tabs.active_tab_mut();
        tab.set_url("https://{{baseUrl}}/items?page=1".into());
        tab.url_editor.move_to(Cursor {
            position: Position { line: 0, column: "https://{{ba".len() },
            selection: None,
        });
        let _ = handle(&mut state, VariableMsg::CompleteUrl("base".into()));
        let tab = state.tabs.active_tab();
        assert_eq!(tab.url, "https://{{base}}/items?page=1");
        assert_eq!(tab.url_editor.text(), tab.url);
        assert_eq!(tab.params[0].key, "page");
    }

    #[test]
    fn body_completion_preserves_unicode_and_following_lines() {
        let dir = crate::test_support::TempDir::new("variable-body");
        let mut state = crate::app::scratch_state(dir.path().to_path_buf());
        let tab = state.tabs.active_tab_mut();
        tab.reset_body_editor("{\n  \"é\": \"{{toKen}}\"\n}");
        let _ = tab.body_editor.update(&iced_code_editor::Message::GotoPosition(1, "  \"é\": \"{{to".chars().count()));
        let _ = handle(&mut state, VariableMsg::CompleteBody("token".into()));
        assert_eq!(state.tabs.active_tab().body_editor.content(), "{\n  \"é\": \"{{token}}\"\n}");
    }
}
