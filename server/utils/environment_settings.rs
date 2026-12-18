// utils/environment_settings.rs
use log::warn;
use std::env;

/// How a PDF is read.
///
/// One switch rather than one flag per stage: the hybrid stages depend on each
/// other (skipping vision and reading a page in sections both need the text
/// layer), so separate flags produced combinations that looked enabled and
/// changed nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PdfExtractionMode {
    /// Every page is rendered and read by vision, exactly as before hybrid
    /// extraction existed.
    Vision,
    /// Each page carries its exact text layer, and pages measured as text-only
    /// skip their vision call.
    Hybrid,
}

impl PdfExtractionMode {
    /// Unset means `Vision`. An unrecognised value also means `Vision`, and
    /// says so: a typo must never switch an environment to hybrid, and must
    /// never leave it on vision without a trace either.
    pub fn parse(value: Option<&str>) -> Self {
        let Some(raw) = value else {
            return PdfExtractionMode::Vision;
        };
        match raw.trim().to_ascii_lowercase().as_str() {
            "vision" => PdfExtractionMode::Vision,
            "hybrid" => PdfExtractionMode::Hybrid,
            _ => {
                warn!(
                    "[Config] PDF_EXTRACTION_MODE={:?} is not vision or hybrid; using vision",
                    raw
                );
                PdfExtractionMode::Vision
            }
        }
    }

    pub fn is_hybrid(self) -> bool {
        self == PdfExtractionMode::Hybrid
    }
}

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
    pub pdf_extraction_mode: PdfExtractionMode,
    pub openai_compatible_model: String,
    pub openai_compatible_model_fallback: String,
    pub openai_compatible_max_tokens: u32,
    pub openai_compatible_reasoning_effort: String,
    pub vision_prompt: String,
    pub openai_compatible_stream_enabled: bool,
    pub vision_pdf_to_img_ttl: u64,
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
        // Hybrid extraction switch. Defaults to vision: hybrid adds a text
        // reading to every page and drops vision from text-only pages, so it is
        // chosen deliberately per environment, not inherited.
        let pdf_extraction_mode =
            PdfExtractionMode::parse(env::var("PDF_EXTRACTION_MODE").ok().as_deref());
        let openai_compatible_model = env::var("OPENAI_COMPATIBLE_MODEL")
            .unwrap_or_else(|_| "openrouter/xiaomi/mimo-v2.5".to_string());
        let openai_compatible_model_fallback = env::var("OPENAI_COMPATIBLE_MODEL_FALLBACK")
            .unwrap_or_else(|_| "openrouter/openai/gpt-5.4-nano".to_string());
        let openai_compatible_max_tokens = env::var("OPENAI_COMPATIBLE_MODEL_MAX_TOKENS")
            .ok()
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(65000);
        // Vision transcription is a copying task, not an analysis task. The
        // reasoning models here default to max/high effort and spend the whole
        // max_tokens budget thinking, finishing on "length" with no content.
        // Default the effort low so the budget goes to the transcription. An
        // empty value omits the reasoning parameter entirely.
        let openai_compatible_reasoning_effort = env::var("OPENAI_COMPATIBLE_REASONING_EFFORT")
            .unwrap_or_else(|_| "low".to_string());
        let vision_prompt = env::var("VISION_PROMPT").unwrap_or_else(|_| "Extract ALL content from this page in well-structured markdown format:- Include ALL text, tables, diagrams, and visual elements- Do not add any final remarks or 'here is the analysis' or any additional text that are not verbatim- Preserve document structure with proper headings, lists, and formatting- For tables, use proper markdown table syntax with aligned columns- For diagrams and figures, describe them in detail with their labels and annotations- Maintain ALL page numbers, references, and citations exactly as shown- Keep all regulatory codes, standards (BS EN, REI, FD, etc.) exactly as written- Preserve all measurements, dimensions, and technical specifications- Include any footnotes, notes, or annotations- DO NOT add any introductory text, explanations, or closing remarks- DO NOT include phrases like 'Let me know' or 'Hope this helps'- Output ONLY the extracted content in markdown format".to_string());
        let openai_compatible_stream_enabled = env::var("OPENAI_COMPATIBLE_STREAM_ENABLED")
            .unwrap_or_else(|_| "true".to_string())
            .to_lowercase()
            == "true";
        let vision_pdf_to_img_ttl = env::var("VISION_PDF_TO_IMG_TTL")
            .unwrap_or_else(|_| "3600".to_string())
            .parse()
            .unwrap_or(3600);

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
            pdf_extraction_mode,
            openai_compatible_model,
            openai_compatible_model_fallback,
            openai_compatible_max_tokens,
            openai_compatible_reasoning_effort,
            vision_prompt,
            openai_compatible_stream_enabled,
            vision_pdf_to_img_ttl,
        }
    }
}

#[cfg(test)]
mod pdf_extraction_mode_tests {
    // `PDF_EXTRACTION_MODE`: the one switch between today's vision-only
    // pipeline and hybrid extraction. What is pinned here is the fail-safe
    // direction - unset and unrecognised both mean vision, so a typo can never
    // turn an environment hybrid - and that compose actually hands the value to
    // the backend, which has no env_file and so receives only what is named.
    use super::PdfExtractionMode;

    #[test]
    fn unset_means_vision() {
        assert_eq!(PdfExtractionMode::parse(None), PdfExtractionMode::Vision);
    }

    #[test]
    fn the_two_known_values_parse() {
        assert_eq!(
            PdfExtractionMode::parse(Some("vision")),
            PdfExtractionMode::Vision
        );
        assert_eq!(
            PdfExtractionMode::parse(Some("hybrid")),
            PdfExtractionMode::Hybrid
        );
    }

    #[test]
    fn case_and_surrounding_whitespace_are_ignored() {
        assert_eq!(
            PdfExtractionMode::parse(Some("  Hybrid \n")),
            PdfExtractionMode::Hybrid
        );
        assert_eq!(
            PdfExtractionMode::parse(Some("VISION")),
            PdfExtractionMode::Vision
        );
    }

    #[test]
    fn an_unrecognised_value_falls_back_to_vision() {
        for raw in ["hybird", "true", "on", "1", ""] {
            assert_eq!(
                PdfExtractionMode::parse(Some(raw)),
                PdfExtractionMode::Vision,
                "{raw:?} must not enable hybrid"
            );
        }
    }

    #[test]
    fn only_hybrid_is_hybrid() {
        assert!(PdfExtractionMode::Hybrid.is_hybrid());
        assert!(!PdfExtractionMode::Vision.is_hybrid());
    }

    #[test]
    fn compose_passes_the_mode_to_the_backend_defaulting_to_vision() {
        let compose = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/compose.yml"))
            .expect("compose.yml at the repo root");
        let backend = compose
            .split("\n  insight-forge:")
            .nth(1)
            .expect("insight-forge service in compose.yml");
        let backend = backend.split("\nvolumes:").next().unwrap_or(backend);
        assert!(
            backend.contains("- PDF_EXTRACTION_MODE=${PDF_EXTRACTION_MODE:-vision}"),
            "insight-forge must name PDF_EXTRACTION_MODE, defaulting to vision"
        );
    }
}
