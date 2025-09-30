use std::{collections::HashMap, sync::Arc};

use tokio::sync::{mpsc, Mutex};
use iced::task::{sipper, Never, Sipper};
use tracing::{error,warn,info,debug};
use tokio::time::{sleep, Duration};

use super::{Route, RouteTable};

//#[derive(Clone,Debug)]
pub enum Command {
    Start((u16, std::sync::Arc<tiny_http::Server>, Arc<Mutex<HashMap<Route, String>>>)),
    AddRoute{ route: Route, data: String },
    DeleteRoute(String),
    Stop,
}

#[derive(Clone,Debug)]
pub enum ServerEvent {
    Initialized(mpsc::Sender<Command>),
    Started,
    RequestReceived(String),
    ResponseSent,
    Error(String),
}


pub fn connect() -> impl Sipper<Never, ServerEvent> {
    sipper(async |mut output| {
        let (sender, mut receiver) = mpsc::channel::<Command>(100);
        output.send(ServerEvent::Initialized(sender)).await;

        // Awaiting start
        let mut port: u16 = 0;
        let mut server = None;
        let mut rt = None;

        while port == 0 {
            if let Some(Command::Start(p)) = receiver.recv().await {
                debug!("Port: {}", port);
                port = p.0;
                server = Some(p.1);
                rt = Some(p.2);
                output.send(ServerEvent::Started).await;
            } else {
                warn!("FEE001: Invalid command received");
                output.send(ServerEvent::Error("Invalid command".to_string())).await;
            }
        }

        let rt = RouteTable::with(rt.unwrap());
        info!("Route table created");
        
        loop {
            tokio::select! {
                _ = async {
                    for req in server.as_ref().unwrap().incoming_requests() {
                        
                        debug!("Incoming request: {}", req.url());
                        
                        output.send(ServerEvent::RequestReceived(format!("{}", req.url() ))).await;
                        let resp = rt.get(Route { verb: req.method().clone(), rt: req.url().to_string(), status_code: None }).await;
                        match req.respond(resp) {
                            Ok(_) => { 
                                debug!("Response successful");
                                output.send(ServerEvent::ResponseSent).await;
                            }
                            Err(e) => {
                                error!("FEE003: Failed to respond: {}", e);
                                output.send(ServerEvent::Error("Failed to respond".to_string())).await;
                            }
                        }
                    }
                } => { info!("Server quit"); },
                _ = async {
                    match receiver.recv().await {
                        Some(Command::AddRoute{ route, data }) => {
                            rt.push(route, data.as_str()).await;
                        }
                        Some(Command::DeleteRoute(url)) => {
                            rt.delete(url.as_str()).await;
                        }
                        _ => {
                            warn!("Not expected here");
                        }
                    }
                } => { info!("Event listener quit"); }
            }
            sleep(Duration::from_millis(100)).await;
        }
    })
}
