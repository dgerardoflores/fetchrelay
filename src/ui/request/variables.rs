//! Variable previews and contextual completions for request editors.
use iced::widget::{column, row, text};
use iced::{Alignment, Element};

use crate::app::AppState;
use crate::message::Message;
use crate::state::variables::{self, VariableMsg};
use crate::ui::components::button::{Size, Variant, button};
use crate::ui::components::tooltip::tooltip;
use crate::ui::theme::{SPACE_XS, TEXT_CAPTION};

/// Show the variables in the URL as clickable, masked previews.
pub fn url_hints<'a>(state: &'a AppState) -> Option<Element<'a, Message>> {
    hints(state, &state.tabs.active_tab().url, false)
}

/// Show referenced variables and suggestions for an editor.
pub fn hints<'a>(state: &'a AppState, value: &str, body: bool) -> Option<Element<'a, Message>> {
    let t = state.tokens();
    let values = variables::available(state);
    let mut chips = row![].spacing(SPACE_XS).align_y(Alignment::Center);
    let mut count = 0;
    for part in value.split("{{").skip(1) {
        let Some((key, _)) = part.split_once("}}") else { continue };
        let key = key.trim();
        let found = values.get(key);
        let dynamic = variables::DYNAMIC_VARIABLES.contains(&key);
        let color = if found.is_some() || dynamic { t.accent_text } else { t.status.error };
        let label = format!("{{{{{key}}}}}");
        let chip = button(t, label, Variant::Ghost, Size::Compact);
        let chip = if let Some((_, scope)) = found {
            chip.on_press(Message::Variables(VariableMsg::Open(scope.clone())))
        } else { chip };
        let hint = match found {
            Some((_, _)) if rustman_core::secrets::is_credential_name(key) => "Sensitive variable · click to edit".to_owned(),
            Some((value, _)) => format!("{} · click to edit", rustman_core::text::head_capped(value, 100)),
            None if dynamic => "Generated when the request is sent".to_owned(),
            None => "Unresolved variable".to_owned(),
        };
        chips = chips.push(tooltip(t, chip.style(move |_, status| {
            let mut style = crate::ui::components::button::style(t, Variant::Ghost, status);
            style.text_color = color; style
        }), hint, None));
        count += 1;
        if count == 8 { break; }
    }
    let completion = completion(state, value, body);
    if count == 0 { return completion; }
    let mut content = column![chips].spacing(SPACE_XS);
    if let Some(completion) = completion { content = content.push(completion); }
    Some(content.into())
}

/// Offer matching variables when the user has typed an unfinished reference.
pub fn completion<'a>(state: &'a AppState, value: &str, body: bool) -> Option<Element<'a, Message>> {
    let prefix = variables::completion_prefix(value)?;
    let t = state.tokens();
    let mut choices = row![text("Variables").size(TEXT_CAPTION).color(t.text_muted)]
        .spacing(SPACE_XS).align_y(Alignment::Center);
    let mut count = 0;
    let mut keys: Vec<String> = variables::available(state).into_keys().collect();
    keys.extend(variables::DYNAMIC_VARIABLES.iter().filter(|key| !keys.iter().any(|k| k == **key)).map(|key| (*key).to_owned()).collect::<Vec<_>>());
    for key in keys.into_iter()
        .filter(|k| k.to_lowercase().starts_with(&prefix.to_lowercase())).take(8)
    {
        let msg = if body { VariableMsg::CompleteBody(key.clone()) } else { VariableMsg::CompleteUrl(key.clone()) };
        choices = choices.push(button(t, key, Variant::Secondary, Size::Compact).on_press(Message::Variables(msg)));
        count += 1;
    }
    if count == 0 { return None; }
    Some(choices.into())
}
