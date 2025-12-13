// utils/thinking_tag_remover.rs

use regex::Regex;
use log::info;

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

    // Remove markdown code fence markers at the beginning and end
    // Pattern: ```markdown at start, ``` at end
    let mut final_result = cleaned.trim().to_string();

    // Remove opening markdown fence (```markdown or ```md)
    if final_result.starts_with("```markdown") {
        final_result = final_result.strip_prefix("```markdown").unwrap().trim_start().to_string();
        info!("Removed opening ```markdown fence");
    } else if final_result.starts_with("```md") {
        final_result = final_result.strip_prefix("```md").unwrap().trim_start().to_string();
        info!("Removed opening ```md fence");
    } else if final_result.starts_with("```") {
        final_result = final_result.strip_prefix("```").unwrap().trim_start().to_string();
        info!("Removed opening ``` fence");
    }

    // Remove closing markdown fence
    if final_result.ends_with("```") {
        final_result = final_result.strip_suffix("```").unwrap().trim_end().to_string();
        info!("Removed closing ``` fence");
    }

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
    fn test_remove_markdown_fences() {
        let input = "```markdown\n# Page 1\n\nActual content here\n```";
        let expected = "# Page 1\n\nActual content here";
        assert_eq!(remove_thinking_tags(input), expected);
    }

    #[test]
    fn test_remove_markdown_fences_with_md() {
        let input = "```md\n# Page 1\n\nActual content here\n```";
        let expected = "# Page 1\n\nActual content here";
        assert_eq!(remove_thinking_tags(input), expected);
    }

    #[test]
    fn test_remove_generic_code_fences() {
        let input = "```\n# Page 1\n\nActual content here\n```";
        let expected = "# Page 1\n\nActual content here";
        assert_eq!(remove_thinking_tags(input), expected);
    }

    #[test]
    fn test_remove_thinking_tags_and_markdown_fences() {
        let input = "```markdown\n◁think▷This is thinking content◁/think▷# Page 1\n\nActual content here\n```";
        let expected = "# Page 1\n\nActual content here";
        assert_eq!(remove_thinking_tags(input), expected);
    }

    #[test]
    fn test_remove_unwanted_phrases() {
        let input = "# Page 1\n\nContent here\n\nLet me know if you need further refinements!";
        let expected = "# Page 1\n\nContent here\n\nLet me know if you need further refinements!";
        assert_eq!(remove_thinking_tags(input), expected);
    }
}