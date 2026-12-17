//! Request scripts, with both lifecycle editors visible together.
use crate::ui::i18n::tr;
use iced::{
    Alignment, Background, Element, Length, Padding,
    widget::{Space, column, container, pick_list, row, text},
};

use crate::{
    message::{Message, RequestMsg, ScriptPhase},
    state::tabs::RequestTabState,
    ui::{
        components::hairline,
        styles,
        theme::{Palette, SPACE_LG, SPACE_MD, TEXT_CAPTION, TEXT_SM, UI_FONT_MEDIUM},
    },
};

pub fn view(tab: &RequestTabState) -> Element<'_, Message> {
    let t = Palette::tokens();
    let pre_request = tab
        .pre_request_editor
        .view()
        .map(|m| Message::Request(RequestMsg::PreRequestScriptEdited(m)));
    let tests = tab
        .test_editor
        .view()
        .map(|m| Message::Request(RequestMsg::TestScriptEdited(m)));
    let pre_request = script_section(
        "Pre-request Script",
        "Before sending · pm.variables / pm.environment",
        ScriptPhase::PreRequest,
        PRE_SNIPPETS,
        pre_request,
        t,
    );
    let tests = script_section(
        "Test Script",
        "After response · pm.test(name, fn)",
        ScriptPhase::PostResponse,
        POST_SNIPPETS,
        tests,
        t,
    );

    column![
        container(pre_request)
            .height(Length::FillPortion(1))
            .width(Length::Fill),
        hairline(t),
        container(tests)
            .height(Length::FillPortion(1))
            .width(Length::Fill),
    ]
    .height(Length::Fill)
    .width(Length::Fill)
    .into()
}

fn script_section<'a>(
    title: &'static str,
    hint: &'static str,
    phase: ScriptPhase,
    snippets: &'static [Snippet],
    editor: Element<'a, Message>,
    t: &'static crate::ui::theme::Tokens,
) -> Element<'a, Message> {
    let menu = pick_list(snippets, None::<Snippet>, move |label| {
        Message::Request(RequestMsg::ScriptSnippetInserted(
            phase,
            snippet_code(label.0).to_owned(),
        ))
    })
    .placeholder(tr("Snippets"))
    .text_size(TEXT_CAPTION)
    .padding([2, 6])
    .style(styles::pick_list);
    let header = row![
        text(tr(title))
            .size(TEXT_SM)
            .font(UI_FONT_MEDIUM)
            .color(t.text),
        Space::new().width(Length::Fill),
        text(tr("JavaScript"))
            .size(TEXT_CAPTION)
            .color(t.text_subtle),
        text(tr(hint))
            .size(TEXT_CAPTION)
            .color(t.text_muted),
        menu,
    ]
    .spacing(SPACE_MD)
    .align_y(Alignment::Center);
    let header = container(header)
        .height(32)
        .width(Length::Fill)
        .padding(Padding {
            left: SPACE_LG,
            right: SPACE_MD,
            ..Padding::ZERO
        })
        .style(move |_| container::Style {
            background: Some(Background::Color(t.chrome)),
            ..Default::default()
        });

    column![
        header,
        hairline(t),
        container(editor)
            .height(Length::Fill)
            .width(Length::Fill),
    ]
    .height(Length::Fill)
    .width(Length::Fill)
    .into()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Snippet(&'static str);

impl std::fmt::Display for Snippet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(tr(self.0))
    }
}

const PRE_SNIPPETS: &[Snippet] = &[
    Snippet("Set environment variable"),
    Snippet("Set local variable"),
    Snippet("Log a variable"),
];
const POST_SNIPPETS: &[Snippet] = &[
    Snippet("Status code is 200"),
    Snippet("Response time is below 500 ms"),
    Snippet("Save a response value"),
];

fn snippet_code(label: &str) -> &'static str {
    match label {
        "Set environment variable" => {
            "pm.environment.set(\"variable_key\", \"variable_value\");\n"
        }
        "Set local variable" => "pm.variables.set(\"variable_key\", \"variable_value\");\n",
        "Log a variable" => "console.log(pm.variables.get(\"variable_key\"));\n",
        "Status code is 200" => {
            "pm.test(\"Status code is 200\", function () {\n    pm.response.to.have.status(200);\n});\n"
        }
        "Response time is below 500 ms" => {
            "pm.test(\"Response time is below 500 ms\", function () {\n    pm.expect(pm.response.responseTime).to.be.below(500);\n});\n"
        }
        "Save a response value" => {
            "const data = pm.response.json();\npm.environment.set(\"variable_key\", data.value);\n"
        }
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_visible_snippet_has_code() {
        for label in PRE_SNIPPETS.iter().chain(POST_SNIPPETS.iter()) {
            assert!(!snippet_code(label.0).is_empty(), "{}", label.0);
        }
    }
}
