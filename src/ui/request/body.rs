use crate::ui::i18n::tr;
use iced::{
    Background, Border, Color, Element, Length,
    widget::{Space, button, column, container, row, text},
};

use crate::{
    domain::request::{BodyType, FormField, FormFieldType},
    message::{Message, RequestMsg},
    state::tabs::RequestTabState,
    ui::{icons, theme::Palette},
};

pub fn view(tab: &RequestTabState) -> Element<'_, Message> {
    match tab.body_type {
        BodyType::None => container(
            column![
                text(tr("No body")).size(13).color(Palette::text_muted()),
                text(tr("Select a body type above"))
                    .size(11)
                    .color(Palette::text_subtle()),
            ]
            .spacing(4)
            .align_x(iced::Alignment::Center),
        )
        .center_x(Length::Fill)
        .padding([24, 8])
        .into(),

        BodyType::Json | BodyType::Text => tab
            .body_editor
            .view()
            .map(|m| Message::Request(RequestMsg::BodyEdited(m))),

        BodyType::FormData | BodyType::Multipart | BodyType::UrlEncoded => form_data_view(tab),

        BodyType::Binary => {
            let size = tab.body_editor.content().len().saturating_div(4).saturating_mul(3);
            container(column![
                text(tr("Binary body")).size(15).color(Palette::text()),
                text(if size == 0 { "Choose a file to send".to_owned() } else {
                    format!("Encoded body · approximately {}", rustman_core::text::human_size(size))
                }).size(12).color(Palette::text_muted()),
                button(text(tr("Choose file…")).size(13))
                    .on_press(Message::Request(RequestMsg::BinaryPick))
                    .padding([6, 12]),
            ].spacing(8)).padding(16).width(Length::Fill).into()
        },

        BodyType::GraphQL => {
            // Postman's layout: query on top, variables underneath. Both panes
            // are code editors, so both keep their own undo history and the
            // shared gutter/theme look.
            let query: Element<Message> = tab
                .body_editor
                .view()
                .map(|m| Message::Request(RequestMsg::BodyEdited(m)));
            let variables: Element<Message> = tab
                .graphql_variables_editor
                .view()
                .map(|m| Message::Request(RequestMsg::GraphQLVariablesEdited(m)));

            column![
                pane_label("Query"),
                container(query)
                    .height(Length::FillPortion(3))
                    .width(Length::Fill),
                pane_label("Variables"),
                container(variables)
                    .height(Length::FillPortion(2))
                    .width(Length::Fill),
            ]
            .spacing(0)
            .height(Length::Fill)
            .into()
        }
    }
}

/// Expand + copy buttons for a form row, shown only when the value is in
/// preview mode (too big/multiline for an inline input). Small values stay
/// directly editable/selectable, so they need neither.
fn preview_actions<'a>(
    tab: &'a RequestTabState,
    field: &'a FormField,
) -> Element<'a, Message> {
    let is_preview = field.field_type == FormFieldType::Text
        && !crate::ui::request::cell::is_inline(&field.value);
    if !is_preview {
        return Space::new().width(0).into();
    }
    let expanded = tab.form_viewers.contains_key(&field.id);
    row![
        button(
            (if expanded {
                icons::chevron_down()
            } else {
                icons::chevron_right()
            })
            .size(10)
            .color(Palette::text_muted())
        )
        .on_press(Message::Request(RequestMsg::FormValueExpandToggled(field.id.clone())))
        .style(iced::widget::button::text)
        .padding([3, 4]),
        button(icons::copy().size(10).color(Palette::text_muted()))
            .on_press(Message::Request(RequestMsg::FormValueCopy(field.id.clone())))
            .style(iced::widget::button::text)
            .padding([3, 4]),
    ]
    .spacing(0)
    .align_y(iced::Alignment::Center)
    .into()
}

/// Height of an expanded form value, in pixels. The page editor scrolls
/// internally, so the row never grows with the value.
const FORM_VIEWER_HEIGHT: f32 = 240.0;

/// Paged full-value editor under an expanded preview row. Pages reuse the
/// response viewer's windowing (`page_starts`), and the page itself renders in
/// the shared code-editor UI — selectable, searchable, scrollable and
/// editable — so working with everything costs one bounded page regardless of
/// value size. Edits write back into the field value at once.
fn form_value_viewer<'a>(
    tab: &'a RequestTabState,
    field: &'a FormField,
) -> Option<Element<'a, Message>> {
    let viewer = tab.form_viewers.get(&field.id)?;
    let count = viewer.page_count();
    let page = viewer.page().min(count - 1);
    let (start, end) = viewer.page_span(&field.value);
    let id = field.id.as_str();
    let editor: Element<'a, Message> = viewer.editor().view().map(move |editor_message| {
        Message::Request(RequestMsg::FormValueEdited(id.to_owned(), editor_message))
    });

    let prev = button(icons::arrow_left().size(11).color(Palette::text_muted()))
        .padding([4, 6])
        .style(iced::widget::button::text);
    let prev = if page > 0 {
        prev.on_press(Message::Request(RequestMsg::FormValuePagePrev(id.to_owned())))
    } else {
        prev
    };
    let next = button(icons::arrow_right().size(11).color(Palette::text_muted()))
        .padding([4, 6])
        .style(iced::widget::button::text);
    let next = if page + 1 < count {
        next.on_press(Message::Request(RequestMsg::FormValuePageNext(id.to_owned())))
    } else {
        next
    };
    Some(
        container(
            column![
                row![
                    prev,
                    text(format!("Page {}/{}", page + 1, count))
                        .size(10)
                        .color(Palette::text_muted()),
                    next,
                    Space::new().width(Length::Fill),
                    text(format!(
                        "{} of {}",
                        rustman_core::text::human_size(end - start),
                        rustman_core::text::human_size(field.value.len())
                    ))
                    .size(10)
                    .color(Palette::text_subtle()),
                ]
                .spacing(4)
                .align_y(iced::Alignment::Center),
                container(editor)
                    .height(Length::Fixed(FORM_VIEWER_HEIGHT))
                    .width(Length::Fill),
            ]
            .spacing(4),
        )
        .style(|_| iced::widget::container::Style {
            background: Some(Background::Color(Palette::surface_high())),
            border: Border {
                color: Palette::border_subtle(),
                width: 1.0,
                radius: 6.0.into(),
            },
            ..Default::default()
        })
        .padding([6, 8])
        .width(Length::Fill)
        .into(),
    )
}

/// Section header above a split pane (GraphQL's Query / Variables).
fn pane_label(label: &'static str) -> Element<'static, Message> {
    container(text(crate::ui::i18n::tr(label)).size(10).color(Palette::text_muted()))
        .style(|_| iced::widget::container::Style {
            background: Some(Background::Color(Palette::background())),
            ..Default::default()
        })
        .padding(iced::Padding {
            top: 3.0,
            right: 8.0,
            bottom: 3.0,
            left: 8.0,
        })
        .width(Length::Fill)
        .into()
}

/// Keep the form grid aligned with the Params and Headers tables.
fn form_data_view(tab: &RequestTabState) -> Element<'_, Message> {
    use iced::widget::{checkbox, pick_list};
    use crate::ui::{components::hairline, theme::TEXT_SM};

    let t = Palette::tokens();
    let multipart = tab.body_type != BodyType::UrlEncoded;
    let heading = |label: &'static str| {
        container(text(crate::ui::i18n::tr(label)).size(TEXT_SM).color(t.text_muted))
            .padding([0, 8])
            .center_y(Length::Fill)
    };
    let lead_width = if multipart { 102.0 } else { 32.0 };
    let header = form_grid(t,
        Space::new().width(lead_width).into(),
        heading("Key").into(),
        heading("Value").into(),
        Space::new().width(32).into(),
    );
    let mut col = column![header, hairline(t)].spacing(0);
    for field in &tab.form_fields {
        let id = field.id.as_str();
        let check = container(
            checkbox(field.enabled)
                .on_toggle(move |_| Message::Request(RequestMsg::FormFieldEnabledToggled(id.to_owned())))
                .size(14)
                .spacing(0)
        ).width(32).center(Length::Fill);
        let lead: Element<Message> = if multipart {
            let selected = if field.field_type == FormFieldType::File { "File" } else { "Text" };
            row![
                check,
                pick_list(&["Text", "File"][..], Some(selected), move |choice| {
                    let kind = if choice == "File" { FormFieldType::File } else { FormFieldType::Text };
                    Message::Request(RequestMsg::FormFieldTypeChanged(id.to_owned(), kind))
                })
                .text_size(TEXT_SM)
                .padding([0, 3])
                .width(70)
                .style(|_, _| iced::widget::pick_list::Style {
                    text_color: Palette::text_muted(),
                    placeholder_color: Palette::text_subtle(),
                    handle_color: Palette::text_muted(),
                    background: Background::Color(Color::TRANSPARENT),
                    border: Border::default(),
                }),
            ].width(102).align_y(iced::Alignment::Center).into()
        } else {
            check.into()
        };
        let key = crate::ui::request::cell::text_cell(
            "Key", &field.key, TEXT_SM, [0, 8], Length::Fill,
            move |s| Message::Request(RequestMsg::FormFieldKeyChanged(id.to_owned(), s)),
        );
        let value: Element<Message> = if multipart && field.field_type == FormFieldType::File {
            let label = field.file_name.as_deref().unwrap_or("Select file");
            container(
                button(text(label).size(TEXT_SM).color(Palette::text()))
                    .on_press(Message::Request(RequestMsg::FormFieldPickFile(id.to_owned())))
                    .style(iced::widget::button::text)
                    .padding([2, 8])
            ).width(Length::Fill).into()
        } else {
            crate::ui::request::cell::text_cell(
                "Value", &field.value, TEXT_SM, [0, 8], Length::Fill,
                move |s| Message::Request(RequestMsg::FormFieldValueChanged(id.to_owned(), s)),
            )
        };
        let end = container(
            button(icons::close().size(10).color(Palette::text_muted()))
                .on_press(Message::Request(RequestMsg::FormFieldRemoved(id.to_owned())))
                .style(iced::widget::button::text)
                .padding(4)
        ).width(32).center(Length::Fill);
        let value = row![value, preview_actions(tab, field)].align_y(iced::Alignment::Center);
        col = col.push(form_grid(t, lead, key, value.into(), end.into())).push(hairline(t));
        if let Some(expanded) = form_value_viewer(tab, field) {
            col = col.push(expanded);
        }
    }
    col = col.push(
        button(
            row![
                text(tr("+")).size(14).color(Palette::accent()),
                text(tr("Add field")).size(TEXT_SM).color(Palette::text_muted()),
            ].spacing(5).align_y(iced::Alignment::Center),
        )
        .on_press(Message::Request(RequestMsg::FormFieldAdded))
        .style(iced::widget::button::text)
        .padding([6, 12]),
    );
    crate::ui::components::scroll::vertical(t, col).height(Length::Fill).into()
}

fn form_grid<'a>(
    t: &'a crate::ui::theme::Tokens,
    lead: Element<'a, Message>,
    key: Element<'a, Message>,
    value: Element<'a, Message>,
    end: Element<'a, Message>,
) -> iced::widget::Row<'a, Message> {
    use crate::ui::{components::vhairline, theme::{HAIRLINE, TABLE_ROW_HEIGHT}};
    row![
        row![lead, container(key).width(Length::Fill).center_y(Length::Fill)]
            .width(Length::FillPortion(40)),
        row![vhairline(t), container(value).width(Length::Fill).center_y(Length::Fill), end]
            .width(Length::FillPortion(60)),
    ]
    .height(TABLE_ROW_HEIGHT - HAIRLINE)
    .align_y(iced::Alignment::Center)
}
