use iced::{widget::{column, row, text_input, text, pick_list, button}, 
    Element, Theme};

use crate::{config::Language, gui::message::Message};

pub fn settings<'a>(app: &'a super::App) -> Element<'a, Message, Theme> {
    let labels = app.config.labels();
    column![
        row![ text(labels.theme.as_str()) ],
        row![ pick_list(Theme::ALL, Some(app.theme()), Message::ThemeSelected) ],
        row![ text(labels.lang.as_str()) ],
        row![ pick_list(Language::ALL, Some(app.config.lang), Message::LanguageSelected) ],
        row![ text(labels.port.as_str()) ],
        row![ text_input("", app.config.port.to_string().as_str()).on_input(Message::PortChanged) ],
        row![ text(labels.text_size.as_str()).width(240.0), button("-").on_press(Message::TextSizeChanged(-0.5)), text(format!("{:2.1}", app.config.text)), button("+").on_press(Message::TextSizeChanged(0.5)) ].padding(app.config.padding),
        row![ text(labels.log_size.as_str()).width(240.0), button("-").on_press(Message::LogSizeChanged(-0.5)), text(format!("{:2.1}", app.config.log_text)), button("+").on_press(Message::LogSizeChanged(0.5)) ].padding(app.config.padding),
        row![ button(labels.cancel.as_str()).on_press(Message::Back), button(labels.save.as_str()).on_press(Message::Save) ].padding(app.config.padding).spacing(app.config.spacing),
    ].spacing(app.config.spacing).into()
}
