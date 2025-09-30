use iced::{widget::{column, row, button, scrollable, text}, 
    Element, Theme};
use time::{OffsetDateTime, macros::format_description};

use crate::gui::message::Message;

pub fn log<'a>(app: &'a super::App) -> Element<'a, Message, Theme> {
    let labels = app.config.labels();
    let idc_close = button(labels.close.as_str());
    let now = std::time::SystemTime::now();
    let datetime: OffsetDateTime = now.into();
    let formatted = datetime.format( format_description!("[hour]:[minute]:[second]") ).unwrap_or(String::new());
    column![
        scrollable( column(app.log.iter().map(|x| text(format!("{}: {}", formatted, x.as_str() )).size(app.config.log_text).into() )) ),
        row![idc_close].align_y(iced::Alignment::Center).padding(app.config.padding).spacing(app.config.spacing),
        ].into()
}
