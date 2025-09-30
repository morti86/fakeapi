use std::sync::Arc;

use iced::{widget::{button, column, row, text_editor}, window, Element, Subscription, Theme
};
use message::Message;
use tiny_http::Method;
use tracing::{debug, error, info};

use crate::{api::{server::ServerEvent, Route, RouteTable}, config::Config};

pub mod message;
mod settings;
mod log;
mod routes;

pub static PADDING: u16 = 10;
static CONF: &str = "./fakeapi.toml";

#[derive(Clone, Debug)]
pub enum AppState {
    Default,
    Settings,
    Log,
    AddRoute,
    EditRoute(String),
    Modal(String),
}

pub struct App {
    config: crate::config::Config,
    routes: RouteTable,
    routes_ui: Vec<Route>,
    state: AppState,

    method: Option<Method>,
    path: String,
    data: text_editor::Content,
    status_code: Option<u16>,

    log: Vec<String>,
    sender: Option<tokio::sync::mpsc::Sender<crate::api::server::Command>>,

    server: Arc<tiny_http::Server>,
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

impl App {
    pub fn new() -> Self {
        let config: Config = toml::from_str( std::fs::read_to_string( "fakeapi.toml" ).unwrap().as_str() ).unwrap();
        let port = config.port;
        Self {
            config,
            routes: RouteTable::new(),
            routes_ui: vec![],
            state: AppState::Default,

            method: None,
            path: String::new(),
            data: text_editor::Content::new(),
            status_code: None,

            log: vec![],
            sender: None,

            server: Arc::new(tiny_http::Server::http(("127.0.0.1",port)).unwrap()),
        }
    }

    

    pub fn view<'a>(&'a self) -> Element<'a, Message> {
        let labels = self.config.labels();

        let idc_settings = button(labels.settings.as_str())
            .on_press(Message::StateChanged(AppState::Settings));
        let idc_log = button(labels.log.as_str())
            .on_press(Message::StateChanged(AppState::Log));
        let idc_default = button(labels.routes.as_str())
            .on_press(Message::Back);
        let idc_add = button(labels.add.as_str())
            .on_press(Message::StateChanged(AppState::AddRoute));
        let idc_start = button(labels.start.as_str())
            .on_press(Message::StartServe);
        let idc_stop = button(labels.stop.as_str())
            .on_press(Message::StopServe);
        column![
            row![idc_settings, idc_log, idc_default, idc_add, idc_start, idc_stop].spacing(2.0).padding(2.0),
            row![
                match &self.state {
                    AppState::Log => {
                        log::log(&self)
                    }
                    AppState::Default => {
                        routes::routes(&self)
                    }
                    AppState::Settings => {
                        settings::settings(&self)
                    }
                    AppState::AddRoute => {
                        routes::add_route(&self)
                    }
                    AppState::EditRoute(r) => {
                        routes::edit_route(&self, r.as_str())
                    }
                    AppState::Modal(r) => {
                        column![ 
                            row![ iced::widget::text(r.as_str()) ].padding(20.0).align_y(iced::Alignment::Center),
                            row![ iced::widget::button("OK").on_press(Message::Back) ].align_y(iced::Alignment::Center),
                            ].into()
                    }
                }
            ].padding(self.config.padding)
        ].padding(10.0).into()
    }

    pub fn theme(&self) -> Theme {
        self.config.theme()
    }

    pub fn subscription(&self) -> Subscription<Message> {
        let subs = vec![
            Subscription::run(crate::api::server::connect).map(|e| Message::SvrEvent(e)),
            window::close_requests().map(|_| Message::StopServe)
            ];
        Subscription::batch(subs)
    }

    pub fn update(&mut self, message: Message) -> iced::Task<Message> {
        match message {
            Message::StateChanged(s) => {
                self.state = s;
            }
            Message::MethodSelected(m) => {
                self.method = Some(m);
            }
            Message::AddEndpoint => {
                let route = Route { verb: self.method.clone().unwrap_or(Method::Get), rt: self.path.clone(), status_code: self.status_code };
                let data = self.data.text();
                let r = self.routes.clone();
                return iced::Task::perform(async move {
                    debug!("Push route");
                    if r.push(route.clone(), data.as_str()).await {
                        debug!("push some");
                        Some(route.clone())
                    } else {
                        debug!("push none");
                        None
                    }
                }, |r| {
                    Message::EndpointUpdate(r)
                });
            }
            Message::DeleteEndpoint(r) => {
                let rt = self.routes.clone();
                return iced::Task::perform(async move {
                    rt.delete(r.as_str()).await;
                    r
                }, |x| {
                    Message::EndpointRemove(x)
                })
            }
            Message::EndpointUpdate(r) => {
                if let Some(route) = r {
                    debug!("Update route: {}", route);
                    return iced::Task::done(Message::Back);
                }
                self.state = AppState::Default;
            }
            Message::EndpointRemove(r) => {
                self.routes_ui.retain(|e| e.rt != r);
            }
            Message::Back => {
                self.state = AppState::Default;
                self.clear_data();
                let rt = self.routes.clone();
                return iced::Task::perform(async move {
                    rt.list_routes().await
                }, |t| {
                    Message::RefreshList(t)
                })
            }
            Message::DataChange(a) => {
                self.data.perform(a);
            }
            Message::SvrEvent(e) => {
                match e {
                    ServerEvent::Error(e) => {
                        self.clear_data();
                        return iced::Task::done(Message::ShowModal(e));
                    }
                    ServerEvent::ResponseSent => {
                        self.log.push(format!("Response sent"));
                    }
                    ServerEvent::Initialized(s) => {
                        info!("Server initialized");
                        self.log.push(format!("Server initialized"));
                        self.sender = Some(s);
                    }
                    ServerEvent::RequestReceived(rq) => {
                        self.log.push(format!("Incoming request for {}", rq));
                    }
                    ServerEvent::Started => {
                        self.log.push(format!("Server started"));
                    }
                }
            }
            Message::EditEndpoint(path) => {
                let r = self.routes_ui.iter().find(|x| x.rt == path);
                if let Some(r) = r {
                    debug!("Edit endpoint: {}", path);
                    let data = self.routes.get_data(r);
                    self.path = r.rt.clone();
                    self.method = Some(r.verb.clone());
                    self.data = text_editor::Content::with_text( data.unwrap_or_default().as_str() );
                    self.state = AppState::EditRoute(path);
                } else {
                    error!("Invalid path: {}", path);
                    self.clear_data();
                }
            }
            Message::StartServe => {
                if let Some(s) = &self.sender {
                    let s = s.clone();
                    let port = self.config.port;
                    let server = self.server.clone();
                    let rt = self.routes.routes().clone();
                    return iced::Task::perform(async move {
                        s.send(crate::api::server::Command::Start( (port, server, rt) )).await
                    }, |e| {
                        match e {
                            Ok(_) => Message::Dupa,
                            Err(e) => Message::ShowModal(e.to_string()),
                        }
                    });
                }
            }
            Message::StopServe => {
                debug!("Stop serve");
                self.server.unblock();
                return iced::Task::done(Message::Close);
            }
            Message::Close => {
                debug!("Close");
                return iced::window::latest().and_then(iced::window::close);
            }
            Message::RefreshList(r) => {
                self.routes_ui = r;
            }
            Message::PathChange(p) => {
                self.path = p;
            }
            Message::ShowModal(e) => {
                self.state = AppState::Modal(e);
            }
            Message::SaveEndpoint => {
                match &self.state {
                    AppState::AddRoute => self.routes_ui.push(Route { 
                        verb: self.method.clone().unwrap_or(Method::Get), 
                        rt: self.path.clone(),
                        status_code: self.status_code,
                    }),
                    _ => {}
                }
            }
            Message::Save => {
                match toml::to_string(&self.config) {
                    Ok(s) => {
                        return iced::Task::perform(async move {
                            tokio::fs::write(CONF, s).await
                        }, |r| {
                            match r {
                                Ok(_) => Message::Back,
                                Err(e) => Message::ShowModal(e.to_string()),
                            }
                        });
                    }
                    Err(e) => {
                        return iced::Task::done(Message::ShowModal(e.to_string()));
                    }
                }
            }
            Message::ThemeSelected(th) => {
                self.config.theme = th.to_string();
            }
            Message::LanguageSelected(l) => {
                self.config.lang = l;
            }
            Message::PortChanged(p) => {
                if let Ok(p) = p.parse() {
                    self.config.port = p;
                }
            }
            Message::TextSizeChanged(x) => {
                if x<0.0 {
                    self.config.text = f32::max(self.config.text+x, 10.0);
                } else {
                    self.config.text = f32::min(self.config.text+x, 24.0);
                }
            }
            Message::LogSizeChanged(x) => {
                if x<0.0 {
                    self.config.log_text = f32::max(self.config.log_text+x, 8.0);
                } else {
                    self.config.log_text = f32::min(self.config.log_text+x, 22.0);
                }
            }
            Message::StatusCodeChanged(sc) => {
                if sc.is_empty() {
                    self.status_code = None;
                } else if let Ok(sc) = sc.parse() {
                    self.status_code = Some(sc);
                }
            }
            Message::Dupa => {
            }
            //_ => {}
        }
        iced::Task::none()
    }

    fn clear_data(&mut self) {
        self.path = String::new();
        self.method = None;
        self.data = text_editor::Content::new();
    }
}
