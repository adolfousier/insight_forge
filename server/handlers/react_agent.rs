// react_agent.rs
use anyhow::Result;
use serde_json::json;
use crate::chat_groq::{GroqClient, GroqResponse};

pub struct ReActAgent {
    client: GroqClient,
    content: String,
}

impl ReActAgent {
    pub fn new(client: GroqClient, content: String) -> Self {
        Self { client, content }
    }

    pub async fn generate_faq(&self) -> Result<String> {
        let mut faq = String::new();
        let mut thought_counter = 1;

        while thought_counter <= 5 {
            let prompt = self.create_prompt(&faq, thought_counter);
            let response = self.get_groq_response(&prompt).await?;
            
            let (reason, act, determine) = self.parse_response(&response);
            
            faq.push_str(&act);
            
            if determine == "STOP" {
                break;
            }
            
            thought_counter += 1;
        }

        Ok(faq)
    }

    fn create_prompt(&self, current_faq: &str, thought_counter: u32) -> String {
        format!(
            "Content: {}\n\nCurrent FAQ: {}\n\nThought {}: Reason about what question and answer to add next. Act by writing the next question and answer. Determine if we should continue or stop.\n\nFormat your response as:\nReason: [Your reasoning]\nAct: [Question and answer in Markdown format]\nDetermine: [CONTINUE or STOP]",
            self.content, current_faq, thought_counter
        )
    }

    async fn get_groq_response(&self, prompt: &str) -> Result<String> {
        let request = json!({
            "model": "openai/gpt-oss-20b",
            "messages": [
                {
                    "role": "system",
                    "content": "You are a ReAct agent tasked with generating an accurate FAQ based on given content."
                },
                {
                    "role": "user",
                    "content": prompt
                }
            ],
            "temperature": 0.7,
            "max_tokens": 1000
        });

        let response: GroqResponse = self.client.complete(request).await?;
        Ok(response.choices[0].message.content.clone())
    }

    fn parse_response(&self, response: &str) -> (String, String, String) {
        let parts: Vec<&str> = response.split('\n').collect();
        let reason = parts.iter().find(|&p| p.starts_with("Reason:")).map_or("", |p| p.trim_start_matches("Reason:").trim());
        let act = parts.iter().find(|&p| p.starts_with("Act:")).map_or("", |p| p.trim_start_matches("Act:").trim());
        let determine = parts.iter().find(|&p| p.starts_with("Determine:")).map_or("", |p| p.trim_start_matches("Determine:").trim());
        
        (reason.to_string(), act.to_string(), determine.to_string())
    }
}
