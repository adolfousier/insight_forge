// utils/environment_settings.rs
use std::env;

#[derive(Clone)]
pub struct EnvironmentSettings {
    pub mode: String,
    pub app_port: u16,
    pub if_ui_base_url: String,
    pub api_key: String,
    pub openai_compatible_api_url: String,
    pub faq_enabled: bool,
    pub groq_api_key: String,
    pub langfuse_public_key: String,
    pub langfuse_secret_key: String,
    pub langfuse_base_url: String,
    pub vision_extraction_enabled: bool,
    pub openai_compatible_model: String,
    pub openai_compatible_model_fallback: String,
    pub openai_compatible_max_tokens: u32,
    pub vision_prompt: String,
    pub openai_compatible_stream_enabled: bool,
    pub vision_pdf_to_img_ttl: u64,
    pub database_url: String,
}

impl EnvironmentSettings {
    pub fn new() -> Self {
        let mode = env::var("MODE").unwrap_or_else(|_| "cli".to_string());
        let app_port = env::var("APP_PORT")
            .unwrap_or_else(|_| "11111".to_string())
            .parse()
            .unwrap_or(8080);
        let if_ui_base_url =
            env::var("IF_UI_BASE_URL").expect("IF_UI_BASE_URL must be set in the environment");
        let api_key = env::var("API_KEY").expect("API_KEY must be set in the environment");
        let openai_compatible_api_url = env::var("OPENAI_COMPATIBLE_API_URL")
            .expect("OPENAI_COMPATIBLE_API_URL must be set in the environment");
        let faq_enabled = env::var("FAQ_ENABLED")
            .unwrap_or_else(|_| "true".to_string())
            .to_lowercase()
            == "true";
        let groq_api_key =
            env::var("GROQ_API_KEY").expect("GROQ_API_KEY must be set in the environment");
        let langfuse_public_key = env::var("LANGFUSE_PUBLIC_KEY")
            .expect("LANGFUSE_PUBLIC_KEY must be set in the environment");
        let langfuse_secret_key = env::var("LANGFUSE_SECRET_KEY")
            .expect("LANGFUSE_SECRET_KEY must be set in the environment");
        let langfuse_base_url = env::var("LANGFUSE_BASE_URL")
            .expect("LANGFUSE_BASE_URL must be set in the environment");
        let vision_extraction_enabled = env::var("VISION_EXTRACTION_ENABLED")
            .unwrap_or_else(|_| "false".to_string())
            .to_lowercase()
            == "true";
        let openai_compatible_model = env::var("OPENAI_COMPATIBLE_MODEL")
            .unwrap_or_else(|_| "openrouter/xiaomi/mimo-v2.5".to_string());
        let openai_compatible_model_fallback = env::var("OPENAI_COMPATIBLE_MODEL_FALLBACK")
            .unwrap_or_else(|_| "openrouter/openai/gpt-5.4-nano".to_string());
        let openai_compatible_max_tokens = env::var("OPENAI_COMPATIBLE_MODEL_MAX_TOKENS")
            .ok()
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(65000);
        let vision_prompt = env::var("VISION_PROMPT").unwrap_or_else(|_| "Extract ALL content from this page in well-structured markdown format:- Include ALL text, tables, diagrams, and visual elements- Do not add any final remarks or 'here is the analysis' or any additional text that are not verbatim- Preserve document structure with proper headings, lists, and formatting- For tables, use proper markdown table syntax with aligned columns- For diagrams and figures, describe them in detail with their labels and annotations- Maintain ALL page numbers, references, and citations exactly as shown- Keep all regulatory codes, standards (BS EN, REI, FD, etc.) exactly as written- Preserve all measurements, dimensions, and technical specifications- Include any footnotes, notes, or annotations- DO NOT add any introductory text, explanations, or closing remarks- DO NOT include phrases like 'Let me know' or 'Hope this helps'- Output ONLY the extracted content in markdown format".to_string());
        let openai_compatible_stream_enabled = env::var("OPENAI_COMPATIBLE_STREAM_ENABLED")
            .unwrap_or_else(|_| "true".to_string())
            .to_lowercase()
            == "true";
        let vision_pdf_to_img_ttl = env::var("VISION_PDF_TO_IMG_TTL")
            .unwrap_or_else(|_| "3600".to_string())
            .parse()
            .unwrap_or(3600);
        let database_url =
            env::var("DATABASE_URL").expect("DATABASE_URL must be set in the environment");

        Self {
            mode,
            app_port,
            if_ui_base_url,
            api_key,
            openai_compatible_api_url,
            faq_enabled,
            groq_api_key,
            langfuse_public_key,
            langfuse_secret_key,
            langfuse_base_url,
            vision_extraction_enabled,
            openai_compatible_model,
            openai_compatible_model_fallback,
            openai_compatible_max_tokens,
            vision_prompt,
            openai_compatible_stream_enabled,
            vision_pdf_to_img_ttl,
            database_url,
        }
    }
}
