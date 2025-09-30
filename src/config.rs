use serde::{Serialize, Deserialize};
use std::collections::BTreeMap;

crate::make_enum!(Language, [English, Polski, Deutsch, Русский, Français, Italiano, Español, Türkçe, 日本語, 中文]);

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Labels {
    pub routes: String,
    pub log: String,
    pub settings: String,
    pub add: String,
    pub edit: String,
    pub delete: String,
    pub method: String,
    pub cancel: String,
    pub save: String,
    pub theme: String,
    pub port: String,
    pub lang: String,
    pub start: String,
    pub stop: String,
    pub close: String,
    pub text_size: String,
    pub log_size: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Config {
    pub theme: String,
    pub port: u16,
    pub lang: Language,

    pub spacing: f32,
    pub padding: f32,

    pub height: f32,
    pub width: f32,
    pub settings_col: f32,

    pub log_text: f32,
    pub text: f32,

    labels: BTreeMap<String, Labels>,
}

impl Config {
    pub fn labels(&self) -> &Labels {
        self.labels.get(self.lang.as_str())
            .unwrap_or( self.labels.get( Language::English.as_str() ).unwrap() )
    }

    pub fn theme(&self) -> iced::Theme {
        iced::Theme::ALL.iter().find(|t|
            t.to_string() == self.theme)
            .cloned()
            .unwrap_or(iced::Theme::Light)
    }
}
