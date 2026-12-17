use crate::ui::i18n::tr;
use iced::widget::{column, row, scrollable, text, text_input};
use iced::{Alignment, Element, Length};

use crate::app::AppState;
use crate::message::Message;
use crate::state::variables::{Scope, VariableMsg as V};
use crate::ui::components::button::{Size, Variant, button_on};
use crate::ui::components::Surface;
use crate::ui::theme::{MONO, SPACE_MD, SPACE_XS, TEXT_SM};

use super::{Dialog, cancel, confirm, paragraph, title, WIDE};

pub(in crate::ui::layout) fn variables_dialog(state: &AppState) -> Element<'_, Message> {
    let t = state.tokens();
    let Some(editor) = &state.variable_editor else { return iced::widget::Space::new().into() };
    let name = match &editor.scope {
        Scope::Global => "Global variables".to_owned(),
        Scope::Collection(id) => format!("Collection variables · {}", state.collections.iter().find(|c| &c.id == id).map_or("", |c| c.name.as_str())),
        Scope::Environment(id) => format!("Environment variables · {}", state.environments.iter().find(|e| &e.id == id).map_or("", |e| e.name.as_str())),
    };
    let send = Message::Variables;
    let mut rows = column![
        row![text(tr("Variable")).size(TEXT_SM).width(Length::FillPortion(2)),
             text(tr("Value")).size(TEXT_SM).width(Length::FillPortion(3))].spacing(SPACE_MD)
    ].spacing(SPACE_XS);
    for (i, (key, value)) in editor.rows.iter().enumerate() {
        let sensitive = fetchrelay_core::secrets::is_credential_name(key);
        rows = rows.push(row![
            text_input(tr("Variable name"), key).font(MONO).size(TEXT_SM)
                .on_input(move |v| send(V::Key(i, v))).width(Length::FillPortion(2)),
            text_input(tr("Value"), value).size(TEXT_SM).secure(sensitive && !editor.reveal)
                .on_input(move |v| send(V::Value(i, v))).width(Length::FillPortion(3)),
            button_on(t, Surface::Raised, tr("Remove"), Variant::Ghost, Size::Compact)
                .on_press(send(V::Remove(i))),
        ].spacing(SPACE_MD).align_y(Alignment::Center));
    }
    let mut body = column![
        paragraph(t, "Changes are saved to this workspace when you select Save."),
        scrollable(rows).height(220),
        row![
            button_on(t, Surface::Raised, tr("Add variable"), Variant::Secondary, Size::Regular).on_press(send(V::Add)),
            button_on(t, Surface::Raised, if editor.reveal { "Hide sensitive values" } else { "Show sensitive values" },
                Variant::Ghost, Size::Regular).on_press(send(V::Reveal)),
        ].spacing(SPACE_MD),
    ].spacing(SPACE_MD);
    if let Some(error) = &editor.error {
        body = body.push(text(error).size(TEXT_SM).color(t.status.error));
    }
    Dialog {
        width: WIDE + 100.0,
        title: title(t, name),
        subtitle: None,
        body: body.into(),
        footer: vec![cancel(t, "Cancel", send(V::Close)), confirm(t, "Save", send(V::Save))],
        dismiss: send(V::Close),
    }.view(t)
}
