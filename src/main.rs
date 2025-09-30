#![allow(dead_code)]

mod api;
mod gui;
mod utils;
mod config;
mod error;

use tracing::debug;
#[cfg(debug_assertions)]
use tracing_subscriber::EnvFilter;

pub fn run(theme: &str) -> Result<(), iced::Error> {
    for e in iced::Theme::ALL {

        debug!("Run with theme {}", theme);
        if theme.to_string() == e.to_string() {
            return iced::application(gui::App::new, gui::App::update, gui::App::view)
                .theme(gui::App::theme)
                .window_size(iced::Size::new(480.0,800.0))
                .subscription(gui::App::subscription)
                .exit_on_close_request(false)
                .run();
        }
    }
    iced::application(gui::App::default, gui::App::update, gui::App::view)
        .subscription(gui::App::subscription)
        .exit_on_close_request(false)
        .run()
}

fn main() {
    #[cfg(debug_assertions)]
    let filter = EnvFilter::new("debug,naga=off");

    #[cfg(debug_assertions)]
    tracing_subscriber::fmt()
        .with_thread_names(true)
        .with_env_filter(filter)
        .with_max_level(tracing::Level::DEBUG)
        .init();

    #[cfg(not(debug_assertions))]
    tracing_subscriber::fmt()
        .with_thread_names(true)
        .with_max_level(tracing::Level::INFO)
        .init();

    let _ = run("Tokyo Night");
}
