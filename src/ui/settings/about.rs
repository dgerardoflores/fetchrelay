use crate::ui::i18n::tr;
use iced::widget::{column, row, svg, text};
use iced::{Alignment, Element};

use crate::app::AppState;
use crate::message::{AppMsg, Message};
#[cfg(feature = "self-update")]
use crate::message::SettingsMsg;
use crate::ui::components::Surface;
use crate::ui::components::button::{Size, Variant, button_on};
use crate::ui::theme::{CONTROL_LG, SPACE_LG, SPACE_MD, SPACE_XL, SPACE_XS, TEXT_LG, TEXT_SM, Tokens, UI_FONT_MEDIUM};

const LOGO: &[u8] = include_bytes!("../../../public/fetchrelay-logo.svg");


pub fn view<'a>(state: &'a AppState, t: &'static Tokens) -> Element<'a, Message> {
    let link = |label: &'static str, url: String| {
        button_on(t, Surface::Raised, label, Variant::Secondary, Size::Regular).on_press(Message::App(AppMsg::OpenUrl(url)))
    };
    let mut page = column![
        row![
            svg(svg::Handle::from_memory(LOGO)).width(CONTROL_LG).height(CONTROL_LG),
            column![
                text(format!("FetchRelay {}", env!("CARGO_PKG_VERSION"))).size(TEXT_LG).font(UI_FONT_MEDIUM).color(t.text),
                text(tr("A native API client. Everything stays on this machine: no account, no telemetry."))
                    .size(TEXT_SM)
                    .color(t.on_raised.text_muted),
            ]
            .spacing(SPACE_XS / 2.0),
        ]
        .spacing(SPACE_LG)
        .align_y(Alignment::Center),
        row![
            link(tr("Open log folder"), state.data_dir.to_string_lossy().into_owned()),
        ].spacing(SPACE_MD),
        text(tr("Built in Rust with iced")).size(TEXT_SM).color(t.text_subtle),
    ]
    .spacing(SPACE_XL);
    if let Some(repository) = option_env!("FETCHRELAY_RELEASE_REPOSITORY").filter(|s| {
        let parts: Vec<_> = s.split('/').collect();
        parts.len() == 2 && parts.iter().all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b)))
    }) {
        page = page.push(row![
            link(tr("Source on GitHub"), format!("https://github.com/{repository}")),
            link(tr("Report a bug"), format!("https://github.com/{repository}/issues")),
        ].spacing(SPACE_MD));
    }
    #[cfg(feature = "self-update")]
    {
        page = page.push(updates(state, t));
    }
    page.into()
}

#[cfg(feature = "self-update")]
fn updates<'a>(state: &'a AppState, t: &'static Tokens) -> Element<'a, Message> {
    use crate::app::UpdateState;
    use crate::message::UpdateMsg;
    let busy = matches!(state.update, UpdateState::Checking | UpdateState::Installing);
    let status = match &state.update {
        UpdateState::Idle => "Not checked yet",
        UpdateState::Checking => "Checking…",
        UpdateState::Available(_) => "An update is available",
        UpdateState::Installing => "Downloading the update…",
        UpdateState::Ready(_) => "Installed. Restart to use it.",
        UpdateState::UpToDate => "You're on the latest version",
        UpdateState::Failed(_) => "The last check failed",
    };
    let check = button_on(t, Surface::Raised, tr("Check for updates"), Variant::Secondary, Size::Regular)
        .on_press_maybe((!busy).then_some(Message::Update(UpdateMsg::Check)));
    super::rows(
        t,
        vec![
            super::setting_row(t, "Updates", status, check),
            super::setting_row(
                t,
                "Check on launch",
                "Off means no network at all when FetchRelay starts.",
                super::switch(t, state.auto_check_updates, Message::Settings(SettingsMsg::AutoCheckUpdatesToggled)),
            ),
        ],
    )
}
