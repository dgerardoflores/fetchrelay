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
        BodyType::None => Space::new().width(Length::Fill).height(Length::Fill).into(),

        BodyType::Json | BodyType::Text | BodyType::Xml | BodyType::Html | BodyType::JavaScript => tab
            .body_editor
            .view()
            .map(|m| Message::Request(RequestMsg::BodyEdited(m))),

        BodyType::FormData | BodyType::Multipart | BodyType::UrlEncoded => form_data_view(tab),

        BodyType::Binary => {
            let size = tab.body_editor.content().len().saturating_div(4).saturating_mul(3);
            let label = if size == 0 { tr("Select file").to_owned() }
                else { format!("{} · {}", tr("File"), fetchrelay_core::text::human_size(size)) };
            container(
                button(text(label).size(crate::ui::theme::TEXT_MD).color(Palette::text_muted()))
                    .on_press(Message::Request(RequestMsg::BinaryPick))
                    .style(|_, _| iced::widget::button::Style {
                        background: Some(Background::Color(Palette::background())),
                        border: Border { color: Palette::border_subtle(), width: 1.0, radius: 6.0.into() },
                        ..Default::default()
                    })
                    .padding([8, 12]).width(280),
            ).padding([4, 12]).into()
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
                        fetchrelay_core::text::human_size(end - start),
                        fetchrelay_core::text::human_size(field.value.len())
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
    container(text(crate::ui::i18n::tr(label)).size(crate::ui::theme::TEXT_CAPTION).color(Palette::text_muted()))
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

/// Stable focus target when typing into the new-row inputs.
pub fn form_input_id(id: &str, column: crate::message::FormColumn) -> iced::widget::Id {
    iced::widget::Id::from(format!("form-{column:?}-{id}"))
}

/// Form rows share their columns with the trailing editable row.
fn form_data_view(tab: &RequestTabState) -> Element<'_, Message> {
    use iced::{Alignment, widget::{checkbox, pick_list, text_input}};
    use crate::message::FormColumn;
    use crate::ui::{components::hairline, theme::TEXT_MD};
    let t = Palette::tokens();
    let multipart = tab.body_type != BodyType::UrlEncoded;
    let heading = |label: &'static str| container(text(tr(label)).size(TEXT_MD).color(Palette::text_muted())).padding([0, 8]);
    let header = form_grid(t,
        row![Space::new().width(32), heading("Key")].into(),
        heading("Value").into(), heading("Description").into(),
    );
    let mut col = column![header, hairline(t)].spacing(0);
    for field in &tab.form_fields {
        if field.key.is_empty() && field.value.is_empty() && field.description.is_empty()
            && field.field_type == FormFieldType::Text { continue; }
        let id = field.id.as_str();
        let check = container(checkbox(field.enabled)
            .on_toggle(move |_| Message::Request(RequestMsg::FormFieldEnabledToggled(id.to_owned())))
            .size(14).spacing(0)
            .style(move |_, status| {
                let mut style = crate::ui::components::kv_table::checkbox_style(t, status);
                style.background = Background::Color(t.raised);
                style.icon_color = t.text;
                style.border.color = t.border;
                style.border.width = 1.0;
                style
            }))
            .width(32).center_y(Length::Fill).align_x(Alignment::Center);
        let input = |column, label, value: &str| -> Element<'_, Message> {
            if !crate::ui::request::cell::is_inline(value) {
                return crate::ui::request::cell::preview(value, t);
            }
            text_input(tr(label), value).id(form_input_id(id, column))
                .on_input(move |s| Message::Request(match column {
                    FormColumn::Key => RequestMsg::FormFieldKeyChanged(id.to_owned(), s),
                    FormColumn::Value => RequestMsg::FormFieldValueChanged(id.to_owned(), s),
                    FormColumn::Description => RequestMsg::FormFieldDescriptionChanged(id.to_owned(), s),
                }))
                .size(TEXT_MD).padding([0, 8])
                .style(move |_, status| crate::ui::components::field::cell(t, status)).into()
        };
        let key = input(FormColumn::Key, "Key", &field.key);
        let key: Element<'_, Message> = if multipart {
            let selected = if field.field_type == FormFieldType::File { tr("File") } else { tr("Text") };
            row![check, container(key).width(Length::Fill),
                pick_list(vec![tr("Text"), tr("File")], Some(selected), move |choice| {
                    let kind = if choice == tr("File") { FormFieldType::File } else { FormFieldType::Text };
                    Message::Request(RequestMsg::FormFieldTypeChanged(id.to_owned(), kind))
                }).text_size(TEXT_MD).padding([0, 3]).width(66)
                .style(|_, _| iced::widget::pick_list::Style {
                    text_color: Palette::text(), placeholder_color: Palette::text_subtle(),
                    handle_color: Palette::text_muted(), background: Background::Color(Color::TRANSPARENT),
                    border: Border::default(),
                })].align_y(Alignment::Center).into()
        } else { row![check, container(key).width(Length::Fill)].align_y(Alignment::Center).into() };
        let value: Element<'_, Message> = if multipart && field.field_type == FormFieldType::File {
            button(text(field.file_name.as_deref().unwrap_or(tr("Select file"))).size(TEXT_MD))
                .on_press(Message::Request(RequestMsg::FormFieldPickFile(id.to_owned())))
                .style(iced::widget::button::text).padding([0, 8]).into()
        } else { input(FormColumn::Value, "Value", &field.value) };
        let description = row![container(input(FormColumn::Description, "Description", &field.description)).width(Length::Fill),
            button(icons::close().size(12)).on_press(Message::Request(RequestMsg::FormFieldRemoved(id.to_owned())))
                .style(iced::widget::button::text).padding([2, 4])].align_y(Alignment::Center);
        let value = row![container(value).width(Length::Fill), preview_actions(tab, field)]
            .align_y(Alignment::Center);
        col = col.push(form_grid(t, key, value.into(), description.into())).push(hairline(t));
        if let Some(expanded) = form_value_viewer(tab, field) { col = col.push(expanded); }
    }
    let empty_id = tab.form_fields.iter().find(|f| f.field_type == FormFieldType::Text
        && f.key.is_empty() && f.value.is_empty() && f.description.is_empty()).map(|f| f.id.as_str());
    let blank = move |column, label| {
        let mut input = text_input(tr(label), "");
        if let Some(id) = empty_id {
            input = input.id(form_input_id(id, column));
        }
        input.on_input(move |s| Message::Request(if let Some(id) = empty_id {
            match column {
                FormColumn::Key => RequestMsg::FormFieldKeyChanged(id.to_owned(), s),
                FormColumn::Value => RequestMsg::FormFieldValueChanged(id.to_owned(), s),
                FormColumn::Description => RequestMsg::FormFieldDescriptionChanged(id.to_owned(), s),
            }
        } else { RequestMsg::FormFieldAppended(column, s) }))
            .size(TEXT_MD).padding([0, 8])
            .style(move |_, status| crate::ui::components::field::cell(t, status))
    };
    let key = row![Space::new().width(32), container(blank(FormColumn::Key, "Key")).width(Length::Fill)];
    col = col.push(form_grid(t, key.into(), blank(FormColumn::Value, "Value").into(), blank(FormColumn::Description, "Description").into())).push(hairline(t));
    crate::ui::components::scroll::vertical(t, col).height(Length::Fill).into()
}

fn form_grid<'a>(t: &'a crate::ui::theme::Tokens, key: Element<'a, Message>, value: Element<'a, Message>, description: Element<'a, Message>) -> iced::widget::Row<'a, Message> {
    use crate::ui::{components::vhairline, theme::{HAIRLINE, TABLE_ROW_HEIGHT}};
    row![container(key).width(Length::FillPortion(36)).center_y(Length::Fill),
        vhairline(t), container(value).width(Length::FillPortion(32)).center_y(Length::Fill),
        vhairline(t), container(description).width(Length::FillPortion(32)).center_y(Length::Fill)]
        .height(TABLE_ROW_HEIGHT - HAIRLINE).align_y(iced::Alignment::Center)
}
