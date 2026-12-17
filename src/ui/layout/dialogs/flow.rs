//! Edit a portable flow plan and inspect its execution.

use iced::widget::{column, container, scrollable, text, text_editor};
use iced::{Background, Border, Element, Length};

use crate::app::AppState;
use crate::message::{FlowMsg, Message};
use crate::ui::theme::{HAIRLINE, MONO, RADIUS_SM, SPACE_MD, SPACE_XS, TEXT_SM};

use super::{Dialog, WIDE, cancel, confirm, paragraph, title};

pub(in crate::ui::layout) fn flow_dialog(state: &AppState) -> Element<'_, Message> {
    let t = state.tokens();
    let Some(flow) = &state.flow else {
        return iced::widget::Space::new().into();
    };
    let name = state
        .collections
        .iter()
        .find(|c| c.id == flow.collection_id)
        .map_or("", |c| c.name.as_str());
    let send = Message::Flow;
    let editor = text_editor(&flow.editor)
        .font(MONO)
        .size(TEXT_SM)
        .padding(SPACE_MD)
        .height(220)
        .style(move |_, status| text_editor::Style {
            background: Background::Color(t.surface),
            border: Border {
                color: if matches!(status, text_editor::Status::Focused { .. }) {
                    t.accent_text
                } else {
                    t.on_raised.border
                },
                width: HAIRLINE,
                radius: RADIUS_SM.into(),
            },
            placeholder: t.text_subtle,
            value: t.text,
            selection: crate::ui::components::field::selection(t),
        });
    let editor = if flow.running.is_none() {
        editor.on_action(move |action| send(FlowMsg::Edited(action)))
    } else {
        editor
    };
    let mut body = column![
        paragraph(t, "Edit the JSON steps, expected HTTP statuses and JSON pointers. Values extracted by a step are available as {{variables}} in later requests."),
        editor,
    ].spacing(SPACE_MD);
    if let Some(error) = &flow.error {
        body = body.push(text(error).size(TEXT_SM).color(t.on_raised.status.error));
    }
    if !flow.results.is_empty() {
        let mut results = column![].spacing(SPACE_XS);
        for result in &flow.results {
            let status = if result.passed { "PASS" } else { "FAIL" };
            let detail = result.detail.as_deref().unwrap_or("");
            let color = if result.passed {
                t.on_raised.text_muted
            } else {
                t.on_raised.status.error
            };
            results = results.push(
                text(format!(
                    "{status}  {}  {}  {detail}",
                    result.status, result.name
                ))
                .size(TEXT_SM)
                .color(color),
            );
        }
        body = body.push(
            container(scrollable(results))
                .height(110)
                .width(Length::Fill),
        );
    }
    let mut footer = vec![cancel(t, "Close", send(FlowMsg::Close))];
    if flow.running.is_none() {
        footer.push(cancel(t, "Open…", send(FlowMsg::Load)));
        footer.push(cancel(t, "Save…", send(FlowMsg::Save)));
    }
    footer.push(if flow.running.is_some() {
        confirm(t, "Stop", send(FlowMsg::Cancel))
    } else {
        confirm(t, "Run flow", send(FlowMsg::Run))
    });
    Dialog {
        width: WIDE,
        title: title(t, format!("API flow · {name}")),
        subtitle: Some(paragraph(
            t,
            "Runs use a temporary copy of the active environment.",
        )),
        body: body.into(),
        footer,
        dismiss: send(FlowMsg::Close),
    }
    .view(t)
}
