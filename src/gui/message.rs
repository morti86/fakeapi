use iced::{widget::text_editor, Theme};

use crate::api::{server::ServerEvent, Route};

use super::AppState;

#[derive(Debug, Clone)]
pub enum Message {
    DeleteEndpoint(String),
    EditEndpoint(String),
    AddEndpoint,
    StartServe,
    StopServe,

    EndpointUpdate(Option<Route>),
    EndpointRemove(String),
    RefreshList(Vec<Route>),

    StateChanged(AppState),
    Back,

    ShowModal(String),

    MethodSelected(tiny_http::Method),
    PathChange(String),
    DataChange(text_editor::Action),
    SaveEndpoint,

    SvrEvent(ServerEvent),

    ThemeSelected(Theme),
    LanguageSelected(crate::config::Language),
    PortChanged(String),

    TextSizeChanged(f32),
    LogSizeChanged(f32),

    StatusCodeChanged(String),

    Dupa,
    Save,
    Close,
}
