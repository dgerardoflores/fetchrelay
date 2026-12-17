//! The response pane.

use crate::ui::i18n::tr;
use iced::Element;
use iced::widget::{Space, column, row, text};
use iced::{Alignment, Length, Padding};

use crate::message::{Message, ResponseTab};
use crate::state::tabs::RequestTabState;
use crate::ui::components::hairline;
use crate::ui::theme::{SPACE_LG, TAB_BAR_HEIGHT, TEXT_MD, Tokens, UI_FONT_MEDIUM};

pub mod body;
pub mod console;
pub mod cookies;
pub mod header;
pub mod headers;
pub mod states;
pub mod tabs;
pub mod tests;

/// The whole pane: response tabs only once there is a response to show.
pub fn pane<'a>(tab: &'a RequestTabState, t: &'a Tokens, side_by_side: bool) -> Element<'a, Message> {
    if tab.is_loading {
        return states::loading(tab, t);
    }
    if tab.response.is_none() {
        return states::empty(t);
    }
    if let Some(view) = &tab.response_view
        && let Some(failure) = &view.failure
    {
        return states::failed(tab, failure, &view.status, t);
    }
    iced::widget::responsive(move |size| {
        let content = match tab.active_response_tab {
            ResponseTab::Body => body::view(tab),
            ResponseTab::Headers => headers::view(tab),
            ResponseTab::Cookies => cookies::view(tab),
            ResponseTab::Tests => tests::view(tab, t),
        };
        // A wide stacked pane can put response metadata beside the tabs.
        // Split and narrow panes keep a separate heading to avoid clipping.
        if !side_by_side && size.width >= 760.0 {
            let bar = match header::trailing(tab, t) {
                Some(trailing) => tabs::bar(tab, t).trailing(trailing),
                None => tabs::bar(tab, t),
            };
            column![Element::from(bar), content].into()
        } else {
            column![section_header(t, header::trailing(tab, t)), Element::from(tabs::bar(tab, t)), content].into()
        }
    }).into()
}

/// Response metadata stays visible above the response tabs.
fn section_header<'a>(t: &'a Tokens, trailing: Option<Element<'a, Message>>) -> Element<'a, Message> {
    let mut heading = row![
        text(tr("Response")).size(TEXT_MD).font(UI_FONT_MEDIUM).color(t.text),
        Space::new().width(Length::Fill),
    ]
    .align_y(Alignment::Center)
    .height(TAB_BAR_HEIGHT)
    .padding(Padding::new(0.0).left(SPACE_LG).right(SPACE_LG));
    if let Some(trailing) = trailing {
        heading = heading.push(trailing);
    }
    column![heading, hairline(t)].into()
}
