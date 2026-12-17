//! Variable previews and contextual completions for request editors.
use crate::ui::i18n::tr;
use iced::widget::{column, row, text};
use iced::{Alignment, Element, Length};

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
    let completion = completion(state, body);
    if count == 0 { return completion; }
    let mut content = column![chips].spacing(SPACE_XS);
    if let Some(completion) = completion { content = content.push(completion); }
    Some(content.into())
}

/// Offer matching variables when the user has typed an unfinished reference.
pub fn completion<'a>(state: &'a AppState, body: bool) -> Option<Element<'a, Message>> {
    let tab = state.tabs.active_tab();
    let body_focused = tab.active_request_tab == crate::message::RequestTab::Body
        && tab.body_editor.has_keyboard_focus();
    if !body && body_focused { return None; }
    if body && !body_focused { return None; }
    let context = variables::visible_context(state, body)?;
    let keys = variables::candidates(state, &context.prefix);
    if keys.is_empty() { return None; }
    let t = state.tokens();
    let mut choices = column![text(tr("Variables · ↑ ↓ to select · Tab to insert · Esc to close"))
        .size(TEXT_CAPTION).color(t.text_muted)].spacing(SPACE_XS);
    for (i, key) in keys.into_iter().enumerate() {
        let msg = if body { VariableMsg::CompleteBody(key.clone()) } else { VariableMsg::CompleteUrl(key.clone()) };
        let style = if i == state.completion_selected { Variant::Primary } else { Variant::Ghost };
        choices = choices.push(button(t, key, style, Size::Compact)
            .width(Length::Fill).on_press(Message::Variables(msg)));
    }
    Some(iced::widget::container(choices).padding(8).width(340)
        .style(move |_| iced::widget::container::Style {
            background: Some(iced::Background::Color(t.raised)),
            border: iced::Border { color: t.border_strong, width: 1.0, radius: 6.0.into() },
            ..Default::default()
        }).into())
}

/// Keyboard commands are enabled only for the editor that owns the caret.
pub fn shortcut(state: &AppState) -> Option<(Option<iced::widget::Id>, Message, Message, Message, Message)> {
    let tab = state.tabs.active_tab();
    let body = tab.active_request_tab == crate::message::RequestTab::Body
        && matches!(tab.body_type, crate::domain::request::BodyType::Json | crate::domain::request::BodyType::Text | crate::domain::request::BodyType::GraphQL)
        && tab.body_editor.has_keyboard_focus();
    let context = variables::visible_context(state, body)?;
    let keys = variables::candidates(state, &context.prefix);
    let key = keys.get(state.completion_selected).or_else(|| keys.first())?.clone();
    let accept = if body { VariableMsg::CompleteBody(key) } else { VariableMsg::CompleteUrl(key) };
    let target = (!body).then(|| iced::widget::Id::new(super::url_bar::URL_EDITOR_ID));
    Some((target, Message::Variables(accept), Message::Variables(VariableMsg::Move(body, -1)), Message::Variables(VariableMsg::Move(body, 1)), Message::Variables(VariableMsg::Dismiss(body))))
}
