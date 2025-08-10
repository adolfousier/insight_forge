// utils/thinking_tag_remover.rs

use regex::Regex;
use log::{debug, info};

pub fn remove_thinking_tags(content: &str) -> String {
    let original_len = content.len();
    let mut cleaned = content.to_string();
    
    // Remove thinking tags: ◁think▷...◁/think▷
    let thinking_regex = Regex::new(r"(?s)◁think▷.*?◁/think▷").unwrap();
    let matches: Vec<_> = thinking_regex.find_iter(&cleaned).collect();
    
    if !matches.is_empty() {
        info!("Found {} thinking tag(s) to remove", matches.len());
        cleaned = thinking_regex.replace_all(&cleaned, "").to_string();
    }
    
    let final_result = cleaned.trim().to_string();
    let final_len = final_result.len();
    
    if original_len != final_len {
        info!("Content cleaned: {} -> {} characters ({} removed)", 
              original_len, final_len, original_len - final_len);
    }
    
    final_result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_remove_thinking_tags() {
        let input = "◁think▷This is thinking content◁/think▷# Page 1\n\nActual content here";
        let expected = "# Page 1\n\nActual content here";
        assert_eq!(remove_thinking_tags(input), expected);
    }

    #[test]
    fn test_remove_unwanted_phrases() {
        let input = "# Page 1\n\nContent here\n\nLet me know if you need further refinements!";
        let expected = "# Page 1\n\nContent here";
        assert_eq!(remove_thinking_tags(input), expected);
    }
}