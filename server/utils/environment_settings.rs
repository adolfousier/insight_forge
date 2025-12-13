// utils/environment_settings.rs
use std::env;

#[derive(Clone)]
pub struct EnvironmentSettings {
    pub mode: String,
    pub app_port: u16,
    pub if_ui_base_url: String,
    pub api_key: String,
    //pub autonomous_browser_container_name: String,
    //pub container_name: String,
    //pub neura_api_key: String,
    //pub neura_chat_completions_api_url: String,
    pub neura_api_url: String,
    pub faq_enabled: bool,
    pub groq_api_key: String,
    pub langfuse_public_key: String,
    pub langfuse_secret_key: String,
    pub langfuse_base_url: String,
    pub vision_extraction_enabled: bool,
    pub neura_router_api_url: String,
    pub neura_router_api_model: String,
    pub neura_router_api_model_fallback: String,
    pub vision_prompt: String,
    pub neura_router_stream_enabled: bool,
    pub vision_pdf_to_img_ttl: u64,
    pub database_url: String,
}

impl EnvironmentSettings {
    pub fn new() -> Self {
        let mode = env::var("MODE").unwrap_or_else(|_| "cli".to_string());
        let app_port = env::var("APP_PORT").unwrap_or_else(|_| "11111".to_string()).parse().unwrap_or(8080);
        let if_ui_base_url = env::var("IF_UI_BASE_URL").expect("IF_UI_BASE_URL must be set in the environment");           
        let api_key = env::var("API_KEY").expect("API_KEY must be set in the environment");
        //let autonomous_browser_container_name = env::var("AUTONOMOUS_BROWSER_CONTAINER_NAME").unwrap_or_else(|_| "autonomous_browser_v1".to_string());
        //let container_name = env::var("CONTAINER_NAME").unwrap_or_else(|_| "insight_forge_server".to_string());
        //let neura_api_key = env::var("NEURA_API_KEY").expect("NEURA_API_KEY must be set in the environment");   
        //let neura_chat_completions_api_url = env::var("NEURA_CHAT_COMPLETIONS_API_URL").expect("NEURA_CHAT_COMPLETIONS_API_URL must be set in the environment");
        let neura_api_url = env::var("NEURA_API_URL").expect("NEURA_API_URL must be set in the environment");   
        let faq_enabled = env::var("FAQ_ENABLED").unwrap_or_else(|_| "true".to_string()).to_lowercase() == "true";
        let groq_api_key = env::var("GROQ_API_KEY").expect("GROQ_API_KEY must be set in the environment");            
        let langfuse_public_key = env::var("LANGFUSE_PUBLIC_KEY").expect("LANGFUSE_PUBLIC_KEY must be set in the environment");   
        let langfuse_secret_key = env::var("LANGFUSE_SECRET_KEY").expect("LANGFUSE_SECRET_KEY must be set in the environment");
        let langfuse_base_url = env::var("LANGFUSE_BASE_URL").expect("LANGFUSE_BASE_URL must be set in the environment");           
        let vision_extraction_enabled = env::var("VISION_EXTRACTION_ENABLED").unwrap_or_else(|_| "false".to_string()).to_lowercase() == "true";
        let neura_router_api_url = env::var("NEURA_ROUTER_API_URL").unwrap_or_else(|_| "https://api-bsr.truelens.tech/v1/router/parallel/chat/completions".to_string());
        let neura_router_api_model = env::var("NEURA_ROUTER_API_MODEL").unwrap_or_else(|_| "openrouter/moonshotai/kimi-vl-a3b-thinking:free".to_string());
        let neura_router_api_model_fallback = env::var("NEURA_ROUTER_API_MODEL_FALLBACK").unwrap_or_else(|_| "openrouter/moonshotai/kimi-vl-a3b-thinking".to_string());
        let vision_prompt = env::var("VISION_PROMPT").unwrap_or_else(|_| "Extract ALL content from this page in well-structured markdown format:- Include ALL text, tables, diagrams, and visual elements- Do not add any final remarks or 'here is the analysis' or any additional text that are not verbatim- Preserve document structure with proper headings, lists, and formatting- For tables, use proper markdown table syntax with aligned columns- For diagrams and figures, describe them in detail with their labels and annotations- Maintain ALL page numbers, references, and citations exactly as shown- Keep all regulatory codes, standards (BS EN, REI, FD, etc.) exactly as written- Preserve all measurements, dimensions, and technical specifications- Include any footnotes, notes, or annotations- DO NOT add any introductory text, explanations, or closing remarks- DO NOT include phrases like 'Let me know' or 'Hope this helps'- Output ONLY the extracted content in markdown format".to_string());
        let neura_router_stream_enabled = env::var("NEURA_ROUTER_STREAM_ENABLED").unwrap_or_else(|_| "true".to_string()).to_lowercase() == "true";
        let vision_pdf_to_img_ttl = env::var("VISION_PDF_TO_IMG_TTL").unwrap_or_else(|_| "3600".to_string()).parse().unwrap_or(3600);
        let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set in the environment");
        
        Self {
            mode,
            app_port,
            if_ui_base_url,
            api_key,
            //autonomous_browser_container_name,
            //container_name,
            //neura_api_key,
            //neura_chat_completions_api_url,
            neura_api_url,
            faq_enabled,
            groq_api_key,
            langfuse_public_key,
            langfuse_secret_key,
            langfuse_base_url,
            vision_extraction_enabled,
            neura_router_api_url,
            neura_router_api_model,
            neura_router_api_model_fallback,
            vision_prompt,
            neura_router_stream_enabled,
            vision_pdf_to_img_ttl,
            database_url,
        }
    }
}
