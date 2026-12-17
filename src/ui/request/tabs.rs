//! The request pane's tab bar. On the Body tab its end holds the Format
//! action and the body-type menu, so the body starts right under the bar.

use crate::ui::i18n::tr;
use iced::widget::{Space, button, row, text};
use iced::{Alignment, Element, Length};

use crate::domain::request::BodyType;
use crate::message::{AppMsg, MenuId, Message, RequestMsg, RequestTab};
use crate::state::tabs::RequestTabState;
use crate::ui::components::button::{Size, Variant, button as standard_button};
use crate::ui::components::menu::{self, Align, Item};
use crate::ui::components::tab_bar::{Tab, TabBar};
use crate::ui::theme::{TEXT_SM, Tokens};

const TABS: [(RequestTab, &str); 5] = [
    (RequestTab::Params, "Params"),
    (RequestTab::Headers, "Headers"),
    (RequestTab::Body, "Body"),
    (RequestTab::Auth, "Auth"),
    (RequestTab::Scripts, "Scripts"),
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
        RequestTab::Body => bar,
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
    standard_button(t, label, Variant::Ghost, Size::Compact)
        .on_press(Message::Request(msg))
        .into()
}

/// The six body modes and the raw language selector share one compact row.
pub fn body_selector<'a>(tab: &'a RequestTabState, t: &'a Tokens, open: bool) -> Element<'a, Message> {
    use iced::{Background, Border, Padding};
    use crate::ui::theme::{SPACE_LG, SPACE_MD};
    let modes = [
        (BodyType::None, "none"),
        (BodyType::Multipart, "form-data"),
        (BodyType::UrlEncoded, "x-www-form-urlencoded"),
        (BodyType::Json, "raw"),
        (BodyType::Binary, "binary"),
        (BodyType::GraphQL, "GraphQL"),
    ];
    let mut controls = row![].spacing(SPACE_LG).align_y(Alignment::Center);
    for (kind, label) in modes {
        let active = tab.body_type == kind
            || (kind == BodyType::Json && is_raw(&tab.body_type))
            || (kind == BodyType::Multipart && tab.body_type == BodyType::FormData);
        let dot = iced::widget::container(
            iced::widget::container(Space::new().width(6).height(6))
                .style(move |_| iced::widget::container::Style {
                    background: active.then_some(Background::Color(t.on_primary_action)),
                    border: Border { radius: 8.0.into(), ..Default::default() },
                    ..Default::default()
                }),
        )
        .center(14)
        .style(move |_| iced::widget::container::Style {
            background: Some(Background::Color(if active { t.primary_action_fill } else { t.canvas })),
            border: Border { color: if active { t.primary_action_fill } else { t.border_strong }, width: 1.0, radius: 8.0.into() },
            ..Default::default()
        });
        controls = controls.push(
            button(row![dot, text(tr(label)).size(TEXT_SM)].spacing(6).align_y(Alignment::Center))
                .on_press_maybe((!active).then(|| Message::Request(RequestMsg::BodyTypeChanged(kind))))
                .padding(0)
                .style(move |_, _| iced::widget::button::Style { text_color: t.text, ..Default::default() })
        );
    }
    if is_raw(&tab.body_type) {
        controls = controls.push(raw_menu(tab, t, open));
    }
    let mut bar = row![controls, Space::new().width(Length::Fill)]
        .width(Length::Fill).align_y(Alignment::Center);
    if tab.body_type == BodyType::Json {
        bar = bar.push(button(text(tr("Beautify")).size(TEXT_SM).color(t.primary_action_fill))
            .on_press(Message::Request(RequestMsg::FormatBody))
            .style(iced::widget::button::text).padding([4, 8]));
    }
    iced::widget::container(bar)
        .width(Length::Fill)
        .padding(Padding { left: SPACE_LG, right: SPACE_MD, top: 10.0, bottom: 10.0 })
        .into()
}

fn is_raw(kind: &BodyType) -> bool {
    matches!(kind, BodyType::Json | BodyType::Text | BodyType::Xml | BodyType::Html | BodyType::JavaScript)
}

const RAW_FORMATS: [(BodyType, &str); 5] = [
    (BodyType::Text, "Text"), (BodyType::JavaScript, "JavaScript"),
    (BodyType::Json, "JSON"), (BodyType::Html, "HTML"), (BodyType::Xml, "XML"),
];

fn raw_menu<'a>(tab: &'a RequestTabState, t: &'a Tokens, open: bool) -> Element<'a, Message> {
    let label = RAW_FORMATS.iter().find(|(kind, _)| *kind == tab.body_type).map_or("Text", |(_, label)| *label);
    let trigger = menu::trigger(t, text(tr(label)).size(TEXT_SM).color(t.primary_action_fill), open)
        .on_press(Message::App(AppMsg::MenuToggled(MenuId::BodyType)));
    let panel = open.then(|| {
        let entries = RAW_FORMATS.iter().map(|(kind, label)| {
            Item::new(tr(label), Message::Request(RequestMsg::BodyTypeChanged(kind.clone())))
                .checked(*kind == tab.body_type).into()
        }).collect();
        menu::panel(t, entries, BODY_MENU_WIDTH)
    });
    menu::popover(trigger, panel, Align::Start, Message::App(AppMsg::MenuDismissed))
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
    fn raw_formats_are_distinct_from_other_body_modes() {
        for (kind, _) in RAW_FORMATS { assert!(is_raw(&kind)); }
        for kind in [BodyType::None, BodyType::Multipart, BodyType::UrlEncoded, BodyType::Binary, BodyType::GraphQL] {
            assert!(!is_raw(&kind));
        }
    }
}
