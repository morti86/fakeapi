use iced::{widget::{button, column, pick_list, scrollable, row, text, text_editor, text_input}, Alignment, Element, Padding, Theme};
use tiny_http::Method;

use crate::gui::message::Message;

pub fn routes<'a>(app: &'a super::App) -> Element<'a, Message, Theme> {
    let labels = app.config.labels();
    let padding_top = Padding::new(app.config.padding)
        .top(10.0);
    scrollable(column( 
        app.routes_ui.iter()
        .map(|rt| row![
            text(rt.verb.to_string()).width(80.0),
            text(rt.rt.as_str()).width(220.0),
            button(labels.edit.as_str()).on_press( Message::EditEndpoint(rt.rt.clone()) ),
            button(labels.delete.as_str()).on_press(Message::DeleteEndpoint(rt.rt.clone()))
            ]
                .spacing(app.config.spacing)
                .padding(5.0)
                .align_y(Alignment::Start)
                .into()
                )
    ).align_x(Alignment::End).padding(padding_top) ).into()
}

pub fn add_route<'a>(app: &'a super::App) -> Element<'a, Message, Theme> {
    let labels = app.config.labels();
    let methods = [Method::Get, Method::Head, Method::Post, Method::Put, Method::Delete, Method::Connect, Method::Options, Method::Trace, Method::Patch];
    let status_code = app.status_code
        .map_or(String::new(), |sc| format!("{}", sc));
    
    column![
        row![ pick_list(methods, app.method.clone(), Message::MethodSelected), text_input("route", app.path.as_str()).on_input(Message::PathChange) ].padding(app.config.padding),
        row![ text_input("", status_code.as_str()).on_input(Message::StatusCodeChanged).width(60.0) ].padding(app.config.padding),
        row![ text_editor(&app.data).on_action(Message::DataChange).height(app.config.height) ].padding(app.config.padding),
        row![ button(labels.save.as_str()).on_press(Message::AddEndpoint), button(labels.cancel.as_str()).on_press(Message::Back) ].padding(app.config.padding).spacing(app.config.spacing)

    ].padding(app.config.padding).width(app.config.width).into()
}

pub fn edit_route<'a>(app: &'a super::App, path: &str) -> Element<'a, Message, Theme> {
    let labels = app.config.labels();
    let method = app.method.as_ref().map_or(String::new(), |s| s.to_string());
    let status_code = app.status_code
        .map_or(String::new(), |sc| format!("{}", sc));

    column![
        row![ text(format!("{}: {}", method, path)) ].padding(app.config.padding),
        row![ text_input("", status_code.as_str()).on_input(Message::StatusCodeChanged).width(60.0) ].padding(app.config.padding),
        row![ text_editor(&app.data).on_action(Message::DataChange).height(app.config.height) ].padding(app.config.padding),
        row![ button(labels.save.as_str()).on_press(Message::AddEndpoint), button(labels.cancel.as_str()).on_press(Message::Back) ].padding(app.config.padding).spacing(app.config.spacing)

    ].padding(app.config.padding).width(app.config.width).into()
}

