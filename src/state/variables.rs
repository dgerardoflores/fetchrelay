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
    Move(bool, i8),
    Dismiss(bool),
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

/// A variable reference at the caret. Byte ranges always fall on UTF-8 boundaries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Completion {
    pub range: std::ops::Range<usize>,
    pub prefix: String,
}

pub fn at_cursor(text: &str, cursor: usize) -> Option<Completion> {
    let before = text.get(..cursor)?;
    let start = before.rfind("{{")?;
    let prefix = &before[start + 2..];
    if prefix.contains(['{', '}', '\n', '\r']) { return None; }
    let after = &text[cursor..];
    let end = after.find(['{', '}', '\n', '\r']).and_then(|i| {
        (after[i..].starts_with("}}")
            && after[..i].chars().all(|c| c.is_alphanumeric() || "_-.$".contains(c)))
            .then_some(cursor + i + 2)
    }).unwrap_or(cursor);
    Some(Completion { range: start..end, prefix: prefix.to_owned() })
}

/// Convert the code editor's character-based line and column to a byte offset.
pub fn code_offset(text: &str, line: usize, column: usize) -> Option<usize> {
    let mut offset = 0;
    for (i, part) in text.split_inclusive('\n').enumerate() {
        if i == line {
            let col = part.trim_end_matches(['\n', '\r']).char_indices()
                .map(|(i, _)| i).chain(std::iter::once(part.trim_end_matches(['\n', '\r']).len()))
                .nth(column)?;
            return Some(offset + col);
        }
        offset += part.len();
    }
    (line == text.lines().count() && column == 0 && (text.is_empty() || text.ends_with('\n'))).then_some(text.len())
}

pub fn candidates(state: &AppState, prefix: &str) -> Vec<String> {
    let mut keys: Vec<String> = available(state).into_keys().collect();
    for key in DYNAMIC_VARIABLES {
        if !keys.iter().any(|k| k == key) { keys.push((*key).to_owned()); }
    }
    let prefix = prefix.to_lowercase();
    keys.into_iter().filter(|k| k.to_lowercase().starts_with(&prefix)).take(5).collect()
}

pub fn context(state: &AppState, body: bool) -> Option<Completion> {
    let tab = state.tabs.active_tab();
    if body {
        let text = tab.body_editor.content();
        let (line, col) = tab.body_editor.cursor_position();
        at_cursor(&text, code_offset(&text, line, col)?)
    } else {
        at_cursor(&tab.url, tab.url_editor.cursor().position.column)
    }
}

pub fn visible_context(state: &AppState, body: bool) -> Option<Completion> {
    let context = context(state, body)?;
    if state.completion_dismissed.as_ref().is_some_and(|(target, dismissed)| *target == body && *dismissed == context) {
        None
    } else { Some(context) }
}

pub fn replacement(key: &str) -> String {
    format!("{{{{{key}}}}}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn completion_replaces_the_whole_reference_at_the_caret() {
        let text = "https://{{baseUrl}}/items";
        let ctx = at_cursor(text, "https://{{ba".len()).unwrap();
        assert_eq!(ctx.prefix, "ba");
        assert_eq!(&text[ctx.range.clone()], "{{baseUrl}}");
        assert_eq!(replacement("base"), "{{base}}");
        assert!(at_cursor(text, text.len()).is_none());
    }

    #[test]
    fn unfinished_and_unicode_references_are_safe() {
        let text = "é {{ho /path";
        let ctx = at_cursor(text, "é {{ho".len()).unwrap();
        assert_eq!(&text[ctx.range], "{{ho");
        assert!(at_cursor(text, 1).is_none());
        let malformed = r#"{"x":"{{to", "other": 1}}"#;
        let ctx = at_cursor(malformed, malformed.find("{{to").unwrap() + 4).unwrap();
        assert_eq!(&malformed[ctx.range], "{{to");
        assert_eq!(code_offset("é\n😀{{x", 1, 3), Some("é\n😀{{".len()));
        assert_eq!(code_offset("é\n", 1, 0), Some("é\n".len()));
    }
}
