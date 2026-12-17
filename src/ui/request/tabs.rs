//! The request pane's tab bar. On the Body tab its end holds the Format
//! action and the body-type menu, so the body starts right under the bar.

use crate::ui::i18n::tr;
use iced::widget::{row, text};
use iced::{Alignment, Element};

use crate::domain::request::BodyType;
use crate::message::{AppMsg, MenuId, Message, RequestMsg, RequestTab};
use crate::state::tabs::RequestTabState;
use crate::ui::components::button::{Size, Variant, button};
use crate::ui::components::icon_button::IconSize;
use crate::ui::components::menu::{self, Align, Entry, Item};
use crate::ui::components::tab_bar::{Tab, TabBar};
use crate::ui::components::{icon_button, tooltip};
use crate::ui::icons;
use crate::ui::theme::{TEXT_SM, Tokens};

const TABS: [(RequestTab, &str); 5] = [
    (RequestTab::Params, "Params"),
    (RequestTab::Headers, "Headers"),
    (RequestTab::Body, "Body"),
    (RequestTab::Auth, "Auth"),
    (RequestTab::Scripts, "Scripts"),
];

const BODY_TYPES: [(BodyType, &str); 7] = [
    (BodyType::None, "none"),
    (BodyType::Multipart, "form-data"),
    (BodyType::UrlEncoded, "x-www-form-urlencoded"),
    (BodyType::Json, "raw · JSON"),
    (BodyType::Text, "raw · Text"),
    (BodyType::Binary, "binary"),
    (BodyType::GraphQL, "GraphQL"),
];

/// Width of the body-type menu panel.
const BODY_MENU_WIDTH: f32 = 200.0;

pub fn view<'a>(tab: &'a RequestTabState, t: &'a Tokens, _open_menu: Option<MenuId>) -> Element<'a, Message> {
    let bar = TABS.iter().fold(TabBar::new(t), |bar, (kind, label)| {
        bar.tab(
            Tab::new(label, Message::Request(RequestMsg::TabSelected(kind.clone())))
                .active(&tab.active_request_tab == kind)
                .count(count(tab, kind)),
        )
    });
    match tab.active_request_tab {
        RequestTab::Body => bar.trailing(body_controls(tab, t)),
        RequestTab::Params => bar.trailing(bulk_toggle(t, tab.params_bulk.is_some(), RequestMsg::ParamsBulkToggle)),
        RequestTab::Headers => bar.trailing(bulk_toggle(t, tab.headers_bulk.is_some(), RequestMsg::HeadersBulkToggle)),
        _ => bar,
    }
    .into()
}

/// The rows that will be sent, by the request's own rules: a param needs a
/// key or a value (`?=v` counts), a header needs a name.
fn count(tab: &RequestTabState, kind: &RequestTab) -> usize {
    match kind {
        RequestTab::Params => tab.params.iter().filter(|p| p.enabled && !p.is_blank()).count(),
        RequestTab::Headers => tab.headers.iter().filter(|h| h.enabled && !h.key.is_empty()).count(),
        _ => 0,
    }
}

fn bulk_toggle(t: &Tokens, bulk: bool, msg: RequestMsg) -> Element<'_, Message> {
    let label = if bulk { "Table view" } else { "Bulk edit" };
    button(t, label, Variant::Ghost, Size::Compact)
        .on_press(Message::Request(msg))
        .into()
}

fn body_controls<'a>(tab: &'a RequestTabState, t: &'a Tokens) -> Element<'a, Message> {
    if tab.body_type == BodyType::Json {
        return tooltip(
            t,
            icon_button(t, icons::braces(), IconSize::Small)
                .on_press(Message::Request(RequestMsg::FormatBody)),
            "Format JSON",
            None,
        );
    }
    iced::widget::Space::new().width(0).into()
}

/// Body modes are visible together, as in the request builder's radio row.
pub fn body_selector<'a>(tab: &'a RequestTabState, t: &'a Tokens, open: bool) -> Element<'a, Message> {
    use iced::widget::{button, container};
    use iced::{Background, Border, Length, Padding};
    use crate::ui::theme::{SPACE_LG, SPACE_MD};
    let modes = [
        (BodyType::None, "none"),
        (BodyType::Multipart, "form-data"),
        (BodyType::UrlEncoded, "x-www-form-urlencoded"),
        (BodyType::Json, "raw"),
        (BodyType::Binary, "binary"),
        (BodyType::GraphQL, "GraphQL"),
    ];
    let mut controls = row![].spacing(SPACE_MD).align_y(Alignment::Center);
    for (kind, label) in modes {
        let active = tab.body_type == kind
            || (kind == BodyType::Json && tab.body_type == BodyType::Text)
            || (kind == BodyType::Multipart && tab.body_type == BodyType::FormData);
        let dot = container(
            container(iced::widget::Space::new().width(6).height(6))
                .style(move |_| iced::widget::container::Style {
                    background: active.then_some(Background::Color(t.accent)),
                    border: Border { radius: 4.0.into(), ..Default::default() },
                    ..Default::default()
                }),
        )
        .center(14)
        .style(move |_| iced::widget::container::Style {
            background: Some(Background::Color(t.canvas)),
            border: Border { color: if active { t.accent } else { t.border_strong }, width: 1.0, radius: 8.0.into() },
            ..Default::default()
        });
        let msg = if active { None } else { Some(Message::Request(RequestMsg::BodyTypeChanged(kind))) };
        controls = controls.push(
            button(row![dot, text(crate::ui::i18n::tr(label)).size(TEXT_SM)].spacing(4).align_y(Alignment::Center))
                .on_press_maybe(msg)
                .padding([0.0, 2.0])
                .style(move |_, _| iced::widget::button::Style { text_color: t.text, ..Default::default() })
        );
    }
    if matches!(tab.body_type, BodyType::Json | BodyType::Text) {
        controls = controls.push(body_type_menu(tab, t, open));
    }
    container(controls.wrap().vertical_spacing(4))
        .width(Length::Fill)
        .padding(Padding { left: SPACE_LG, right: SPACE_LG, top: 8.0, bottom: 8.0 })
        .into()
}

fn body_type_menu<'a>(tab: &'a RequestTabState, t: &'a Tokens, open: bool) -> Element<'a, Message> {
    let label = body_type_label(&tab.body_type).strip_prefix("raw · ").unwrap_or("Text");
    let trigger = menu::trigger(t, text(label).size(TEXT_SM), open)
        .on_press(Message::App(AppMsg::MenuToggled(MenuId::BodyType)));
    let panel = open.then(|| {
        let entries = body_type_entries(tab).into_iter().enumerate()
            .filter_map(|(i, entry)| (i == 3 || i == 4 || i >= BODY_TYPES.len()).then_some(entry))
            .collect();
        menu::panel(t, entries, BODY_MENU_WIDTH)
    });
    tooltip(
        t,
        menu::popover(trigger, panel, Align::End, Message::App(AppMsg::MenuDismissed)),
        "Body type",
        None,
    )
}

fn body_type_entries<'a>(tab: &RequestTabState) -> Vec<Entry<'a, Message>> {
    let mut entries: Vec<Entry<'a, Message>> = BODY_TYPES
        .iter()
        .map(|(kind, label)| {
            Item::new(crate::ui::i18n::tr(label), Message::Request(RequestMsg::BodyTypeChanged(kind.clone())))
                .checked(&tab.body_type == kind)
                .into()
        })
        .collect();
    if matches!(tab.body_type, BodyType::Json | BodyType::Text) {
        entries.push(Entry::Separator);
        entries.push(
            Item::new(tr("Indent with tabs"), Message::Request(RequestMsg::ToggleBodyIndentStyle))
                .checked(tab.body_indent_tabs)
                .into(),
        );
    }
    entries
}

pub fn body_type_label(kind: &BodyType) -> &'static str {
    if *kind == BodyType::FormData { return "Form (legacy)"; }
    BODY_TYPES
        .iter()
        .find(|(k, _)| k == kind)
        .map_or("None", |(_, label)| label)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_only_rows_that_will_be_sent() {
        let mut tab = RequestTabState::new();
        let row = |key: &str, enabled| crate::domain::request::KeyValue {
            id: key.to_owned(),
            key: key.to_owned(),
            value: String::new(),
            enabled,
        };
        tab.params = vec![row("page", true), row("", true), row("off", false)];
        assert_eq!(count(&tab, &RequestTab::Params), 1);
        assert_eq!(count(&tab, &RequestTab::Body), 0);
    }

    #[test]
    fn every_body_type_has_a_label_and_the_indent_toggle_only_for_text_bodies() {
        let mut tab = RequestTabState::new();
        for (kind, label) in BODY_TYPES {
            assert_eq!(body_type_label(&kind), label);
        }
        tab.body_type = BodyType::FormData;
        assert_eq!(body_type_entries(&tab).len(), BODY_TYPES.len());
        tab.body_type = BodyType::Json;
        assert_eq!(body_type_entries(&tab).len(), BODY_TYPES.len() + 2);
    }
}
