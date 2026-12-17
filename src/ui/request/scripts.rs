//! Request scripts, with one editor per lifecycle phase.
use iced::{
    Alignment, Background, Element, Length,
    widget::{Space, button, column, container, pick_list, row, text},
};

use crate::{
    message::{Message, RequestMsg, ScriptPhase},
    state::tabs::RequestTabState,
    ui::{components::{hairline, vhairline}, styles, theme::{Palette, TEXT_SM}},
};

pub fn view(tab: &RequestTabState) -> Element<'_, Message> {
    let t = Palette::tokens();
    let phase = tab.script_phase;
    let navigation = column![
        phase_button("Pre-request", ScriptPhase::PreRequest, phase),
        phase_button("Post-response", ScriptPhase::PostResponse, phase),
    ]
    .spacing(2)
    .padding([8, 0])
    .width(142);

    let editor: Element<Message> = match phase {
        ScriptPhase::PreRequest => tab.pre_request_editor.view()
            .map(|m| Message::Request(RequestMsg::PreRequestScriptEdited(m))),
        ScriptPhase::PostResponse => tab.test_editor.view()
            .map(|m| Message::Request(RequestMsg::TestScriptEdited(m))),
    };
    let snippets = match phase {
        ScriptPhase::PreRequest => PRE_SNIPPETS,
        ScriptPhase::PostResponse => POST_SNIPPETS,
    };
    let footer = row![
        text("JavaScript").size(TEXT_SM).color(t.text_subtle),
        Space::new().width(Length::Fill),
        pick_list(snippets, None::<&str>, move |label| {
            Message::Request(RequestMsg::ScriptSnippetInserted(phase, snippet_code(label).to_owned()))
        })
        .placeholder("Snippets")
        .text_size(TEXT_SM)
        .padding([4, 8])
        .style(styles::pick_list),
    ]
    .align_y(Alignment::Center)
    .padding([6, 12]);
    let workspace = column![container(editor).height(Length::Fill), hairline(t), footer]
        .width(Length::Fill)
        .height(Length::Fill);
    row![navigation, vhairline(t), workspace]
        .height(Length::Fill)
        .width(Length::Fill)
        .into()
}

fn phase_button(label: &'static str, phase: ScriptPhase, current: ScriptPhase) -> Element<'static, Message> {
    let t = Palette::tokens();
    let selected = phase == current;
    button(
        row![
            container(Space::new()).width(3).height(Length::Fill)
                .style(move |_| container::Style {
                    background: selected.then_some(Background::Color(t.tab_accent)),
                    ..Default::default()
                }),
            text(label).size(TEXT_SM).color(if selected { t.text } else { t.text_muted }),
        ]
        .spacing(9)
        .align_y(Alignment::Center)
    )
    .on_press(Message::Request(RequestMsg::ScriptPhaseSelected(phase)))
    .width(Length::Fill)
    .height(34)
    .padding(0)
    .style(move |_, status| iced::widget::button::Style {
        background: if selected { Some(t.tab_soft.into()) }
            else if matches!(status, iced::widget::button::Status::Hovered) { Some(t.hover.into()) }
            else { None },
        text_color: t.text,
        ..Default::default()
    })
    .into()
}

const PRE_SNIPPETS: &[&str] = &["Set environment variable", "Set local variable", "Log a variable"];
const POST_SNIPPETS: &[&str] = &["Status code is 200", "Response time is below 500 ms", "Save a response value"];

fn snippet_code(label: &str) -> &'static str {
    match label {
        "Set environment variable" => "pm.environment.set(\"variable_key\", \"variable_value\");\n",
        "Set local variable" => "pm.variables.set(\"variable_key\", \"variable_value\");\n",
        "Log a variable" => "console.log(pm.variables.get(\"variable_key\"));\n",
        "Status code is 200" => "pm.test(\"Status code is 200\", function () {\n    pm.response.to.have.status(200);\n});\n",
        "Response time is below 500 ms" => "pm.test(\"Response time is below 500 ms\", function () {\n    pm.expect(pm.response.responseTime).to.be.below(500);\n});\n",
        "Save a response value" => "const data = pm.response.json();\npm.environment.set(\"variable_key\", data.value);\n",
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_visible_snippet_has_code() {
        for label in PRE_SNIPPETS.iter().chain(POST_SNIPPETS.iter()) {
            assert!(!snippet_code(label).is_empty(), "{label}");
        }
    }
}
