use std::{collections::HashMap, fmt, hash::Hash};

use tiny_http::{Response, Method};
use tokio::sync::Mutex;
use std::sync::Arc;
use tracing::debug;

pub mod server;

#[derive(Debug,Clone,Hash)]
pub struct Route {
    pub verb: Method,
    pub rt: String,
    pub status_code: Option<u16>,
}

impl PartialEq for Route {
    fn eq(&self, r: &Route) -> bool {
        self.verb == r.verb && self.rt == r.rt
    }
}

impl Eq for Route {}

impl fmt::Display for Route {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(format!("{}: {}", self.verb, self.rt).as_str())
    }
}

impl Route {
    pub fn new(verb: Method, rt: String) -> Self {
        Self { verb, rt, status_code: None }
    }
}

#[derive(Debug)]
pub struct RouteTable {
    routes: Arc<Mutex<HashMap<Route, String>>>,
}

impl Clone for RouteTable {
    fn clone(&self) -> Self {
        Self { routes: self.routes.clone() }
    }
}

unsafe impl Send for RouteTable {}

impl RouteTable {
    pub fn new() -> Self {
        Self { routes: Arc::new(Mutex::new(HashMap::new())) }
    }

    pub fn assign(&mut self, a: Arc<Mutex<HashMap<Route, String>>>) {
        self.routes = a;
    }

    pub fn with(routes: Arc<Mutex<HashMap<Route, String>>>) -> Self {
        Self { routes }
    }

    pub fn routes(&self) -> Arc<Mutex<HashMap<Route, String>>> {
        self.routes.clone()
    }

    pub async fn push(&self, rt: Route, response: &str) -> bool {
        debug!("push: {}", rt);
        let mut r = self.routes.lock().await;
        let res = r.insert(rt, response.to_string()).is_none();
        debug!("Elements: {}", r.len());
        res
    }

    pub async fn get(&self, rt: Route) -> Response<std::io::Cursor<Vec<u8>>> {
        debug!("get: {}", rt);
        let r = self.routes.lock().await;
        debug!("Routes: {:?}", r.keys());
        r.iter()
            .find(|(route, _)| route.verb == rt.verb && route.rt == rt.rt )
            .map(|x| Response::from_string(x.1.clone()).with_status_code(x.0.status_code.unwrap_or(200)) )
            .or(Some( Response::from_string("Not found").with_status_code(404) ) )
            .unwrap()
    }

    pub fn get_data(&self, rt: &Route) -> Option<String> {
        debug!("get: {}", rt);
        let r = self.routes.blocking_lock();
        r.get(rt).cloned()
    }

    pub async fn list(&self) -> Vec<String> {
        debug!("list");
        let r = self.routes.lock().await;
        r.iter().map(|(k,_)| k.to_string())
            .collect()
    }

    pub async fn list_routes(&self) -> Vec<Route> {
        debug!("list");
        let r = self.routes.lock().await;
        r.iter().map(|(k,_)| k.clone())
            .collect()
    }

    pub async fn delete(&self, rt: &str) {
        debug!("delete: {}", rt);
        let mut r = self.routes.lock().await;
        r.retain(|m,_| m.rt != rt.to_string());
    }
}
