//! Editable variable scopes and request completions.
use std::collections::BTreeMap;

use crate::app::AppState;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Scope {
    Global,
    Collection(String),
    Environment(String),
}

#[derive(Debug, Clone)]
pub struct Editor {
    pub scope: Scope,
    pub rows: Vec<(String, String)>,
    pub reveal: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone)]
pub enum VariableMsg {
    Open(Scope),
    Close,
    Add,
    Remove(usize),
    Key(usize, String),
    Value(usize, String),
    Reveal,
    Save,
    CompleteUrl(String),
    CompleteBody(String),
}

/// Dynamic variables supported by the request resolver.
pub const DYNAMIC_VARIABLES: &[&str] = &["$guid", "$randomUUID", "$timestamp", "$randomInt"];

/// Highest-priority values win, matching request variable resolution.
pub fn available(state: &AppState) -> BTreeMap<String, (String, Scope)> {
    let mut values = BTreeMap::new();
    for (key, value) in &state.script_globals {
        values.insert(key.clone(), (value.clone(), Scope::Global));
    }
    if let Some((id, _)) = &state.tabs.active_tab().saved_as
        && let Some(collection) = state.collections.iter().find(|c| &c.id == id)
    {
        for (key, value) in &collection.variables {
            values.insert(key.clone(), (value.clone(), Scope::Collection(id.clone())));
        }
    }
    if let Some(env) = state.environments.iter().find(|e| e.is_active) {
        for (key, value) in &env.variables {
            values.insert(key.clone(), (value.clone(), Scope::Environment(env.id.clone())));
        }
    }
    values
}

/// An unfinished variable at the end of an editor's text.
pub fn completion_prefix(text: &str) -> Option<&str> {
    let (_, prefix) = text.rsplit_once("{{")?;
    (!prefix.contains(['}', '{', '\n', '\r'])).then_some(prefix)
}

pub fn complete(text: &str, key: &str) -> Option<String> {
    let prefix = completion_prefix(text)?;
    let start = text.len() - prefix.len();
    Some(format!("{}{}{}", &text[..start], key, "}}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn completes_only_an_unfinished_reference() {
        assert_eq!(completion_prefix("https://{{ba"), Some("ba"));
        assert_eq!(complete("https://{{ba", "baseUrl").as_deref(), Some("https://{{baseUrl}}"));
        assert_eq!(completion_prefix("{{done}}/items"), None);
    }
}
