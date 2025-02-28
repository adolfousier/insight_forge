// utils/environment_settings.rs

use std::env;

#[derive(Clone)]
pub struct EnvironmentSettings {
    pub mode: String,
    pub port: u16,
    pub api_key: String,
    pub neura_api_key: String,
    pub neura_api_url: String,
    pub faq_enabled: bool,
    pub groq_api_key: String,
    // Other environment settings can be added here
}

impl EnvironmentSettings {
    pub fn new() -> Self {
        let mode = env::var("MODE").unwrap_or_else(|_| "cli".to_string());
        let port = env::var("PORT")
            .unwrap_or_else(|_| "8080".to_string())
            .parse()
            .unwrap_or(8080);
        let api_key = env::var("API_KEY")
            .expect("API_KEY must be set in the environment");   
        let neura_api_key = env::var("NEURA_API_KEY")
            .expect("NEURA_API_KEY must be set in the environment");   
        let neura_api_url = env::var("NEURA_API_URL")
            .expect("NEURA_API_URL must be set in the environment");   
        let faq_enabled = env::var("FAQ_ENABLED")
            .unwrap_or_else(|_| "true".to_string())
            .to_lowercase() == "true";
        let groq_api_key = env::var("GROQ_API_KEY")
            .expect("GROQ_API_KEY must be set in the environment");            
        Self {
            mode,
            port,
            api_key,
            neura_api_key,
            neura_api_url,
            faq_enabled,
            groq_api_key,
            // Initialize other settings here
        }
    }
}