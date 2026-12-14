// utils/thinking_tag_remover.rs

use log::info;
use regex::Regex;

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

    // Remove <think>...</think> tags (standard XML format)
    let think_xml_regex = Regex::new(r"(?s)<think>.*?</think>").unwrap();
    let think_matches: Vec<_> = think_xml_regex.find_iter(&cleaned).collect();

    if !think_matches.is_empty() {
        info!("Found {} <think> tag(s) to remove", think_matches.len());
        cleaned = think_xml_regex.replace_all(&cleaned, "").to_string();
    }

    // A lone closing think tag survives the paired strippers above: the
    // opening tag was consumed as the reasoning-field delimiter upstream, so
    // only the closing tag reaches the content field, with the model's
    // reasoning tail before it on the same line. Drop the tail and the tag,
    // keep the reading after it. The greedy non-newline run lands on the last
    // closing tag of the line, so a line carrying two keeps only the text
    // after the final one. Both notations the paired stripper handles.
    let lone_close_regex = Regex::new(r"[^\n]*(?:</think>|◁/think▷)").unwrap();
    let lone_close_count = lone_close_regex.find_iter(&cleaned).count();
    if lone_close_count > 0 {
        info!(
            "Stripped {} lone closing think tag(s) and their reasoning tail",
            lone_close_count
        );
        cleaned = lone_close_regex.replace_all(&cleaned, "").to_string();
    }

    // Remove <answer> and </answer> tags but keep the content inside
    let answer_open_regex = Regex::new(r"<answer>").unwrap();
    let answer_close_regex = Regex::new(r"</answer>").unwrap();

    let had_answer_tags =
        answer_open_regex.is_match(&cleaned) || answer_close_regex.is_match(&cleaned);
    if had_answer_tags {
        info!("Removing <answer> tags (keeping content)");
        cleaned = answer_open_regex.replace_all(&cleaned, "").to_string();
        cleaned = answer_close_regex.replace_all(&cleaned, "").to_string();
    }

    // Remove markdown code fence markers at the beginning and end
    // Pattern: ```markdown at start, ``` at end
    let mut final_result = cleaned.trim().to_string();

    // Remove opening markdown fence (```markdown or ```md)
    if final_result.starts_with("```markdown") {
        final_result = final_result
            .strip_prefix("```markdown")
            .unwrap()
            .trim_start()
            .to_string();
        info!("Removed opening ```markdown fence");
    } else if final_result.starts_with("```md") {
        final_result = final_result
            .strip_prefix("```md")
            .unwrap()
            .trim_start()
            .to_string();
        info!("Removed opening ```md fence");
    } else if final_result.starts_with("```") {
        final_result = final_result
            .strip_prefix("```")
            .unwrap()
            .trim_start()
            .to_string();
        info!("Removed opening ``` fence");
    }

    // Remove closing markdown fence
    if final_result.ends_with("```") {
        final_result = final_result
            .strip_suffix("```")
            .unwrap()
            .trim_end()
            .to_string();
        info!("Removed closing ``` fence");
    }

    // Collapse runs of &nbsp; entities to a single space. The vision model
    // pads table-of-contents indentation and header alignment with them, and
    // stored markdown renders them literally: a 30,000-character page of
    // "&nbsp;&nbsp;&nbsp;..." is one file in the cache. One entity or fifty,
    // the readable result is the same single space.
    let nbsp_regex = Regex::new(r"(?:&nbsp;)+").unwrap();
    let nbsp_count = nbsp_regex.find_iter(&final_result).count();
    if nbsp_count > 0 {
        final_result = nbsp_regex.replace_all(&final_result, " ").to_string();
        info!("Collapsed {} &nbsp; run(s) to spaces", nbsp_count);
    }

    let final_len = final_result.len();

    if original_len != final_len {
        info!(
            "Content cleaned: {} -> {} characters ({} removed)",
            original_len,
            final_len,
            original_len - final_len
        );
    }

    final_result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_remove_thinking_tags() {
        let input = "◁think▷This is thinking content◁/think▷--- Page 1 ---\n\nActual content here";
        let expected = "--- Page 1 ---\n\nActual content here";
        assert_eq!(remove_thinking_tags(input), expected);
    }

    #[test]
    fn test_remove_markdown_fences() {
        let input = "```markdown\n--- Page 1 ---\n\nActual content here\n```";
        let expected = "--- Page 1 ---\n\nActual content here";
        assert_eq!(remove_thinking_tags(input), expected);
    }

    #[test]
    fn test_remove_markdown_fences_with_md() {
        let input = "```md\n--- Page 1 ---\n\nActual content here\n```";
        let expected = "--- Page 1 ---\n\nActual content here";
        assert_eq!(remove_thinking_tags(input), expected);
    }

    #[test]
    fn test_remove_generic_code_fences() {
        let input = "```\n--- Page 1 ---\n\nActual content here\n```";
        let expected = "--- Page 1 ---\n\nActual content here";
        assert_eq!(remove_thinking_tags(input), expected);
    }

    #[test]
    fn test_remove_thinking_tags_and_markdown_fences() {
        let input = "```markdown\n◁think▷This is thinking content◁/think▷--- Page 1 ---\n\nActual content here\n```";
        let expected = "--- Page 1 ---\n\nActual content here";
        assert_eq!(remove_thinking_tags(input), expected);
    }

    #[test]
    fn test_remove_unwanted_phrases() {
        let input =
            "--- Page 1 ---\n\nContent here\n\nLet me know if you need further refinements!";
        let expected =
            "--- Page 1 ---\n\nContent here\n\nLet me know if you need further refinements!";
        assert_eq!(remove_thinking_tags(input), expected);
    }

    #[test]
    fn test_remove_answer_tags() {
        let input = "<answer>--- Page 1 ---\n\nActual content here</answer>";
        let expected = "--- Page 1 ---\n\nActual content here";
        assert_eq!(remove_thinking_tags(input), expected);
    }

    #[test]
    fn test_remove_think_xml_tags() {
        let input = "<think>This is thinking content</think>--- Page 1 ---\n\nActual content here";
        let expected = "--- Page 1 ---\n\nActual content here";
        assert_eq!(remove_thinking_tags(input), expected);
    }

    #[test]
    fn test_remove_think_and_answer_tags() {
        let input =
            "<think>Thinking here...</think><answer>--- Page 1 ---\n\nActual content here</answer>";
        let expected = "--- Page 1 ---\n\nActual content here";
        assert_eq!(remove_thinking_tags(input), expected);
    }

    #[test]
    fn test_remove_answer_tags_with_markdown_fences() {
        let input = "```markdown\n<answer>--- Page 1 ---\n\nActual content here</answer>\n```";
        let expected = "--- Page 1 ---\n\nActual content here";
        assert_eq!(remove_thinking_tags(input), expected);
    }

    /// A run of &nbsp; padding a table of contents collapses to one space,
    /// not one space per entity. This is the shape BS_8103-3-2009_page_75
    /// arrived in: 30,802 entities of TOC indentation stored verbatim.
    #[test]
    fn nbsp_run_collapses_to_a_single_space() {
        let input = "1. Introduction\t&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;&nbsp;2. Scope";
        assert_eq!(remove_thinking_tags(input), "1. Introduction\t 2. Scope");
    }

    /// An isolated entity is still an entity the model chose to emit, and a
    /// single space is what it means in prose.
    #[test]
    fn isolated_nbsp_becomes_a_plain_space() {
        assert_eq!(remove_thinking_tags("BS&nbsp;8103"), "BS 8103");
    }

    /// A false positive here would mangle legitimate prose, so any entity
    /// that is not exactly &nbsp; must survive untouched.
    #[test]
    fn entities_that_are_not_nbsp_are_left_alone() {
        let input = "a&nbspb &amp; &nbsp;c";
        assert_eq!(remove_thinking_tags(input), "a&nbspb &amp;  c");
    }

    /// Issue #5: the opening think tag is consumed as the reasoning-field
    /// delimiter upstream, so only a lone closing tag reaches content, with
    /// the model's reasoning tail before it on the same line. The tail and
    /// the tag go; the reading after the tag stays.
    #[test]
    fn lone_closing_think_tag_drops_the_reasoning_tail() {
        let input = "--- Page 1 ---\n\nLet me finalize.</think>The base plate is 20 mm thick.";
        let expected = "--- Page 1 ---\n\nThe base plate is 20 mm thick.";
        assert_eq!(remove_thinking_tags(input), expected);
    }

    /// A closing tag at the very start of the line has no tail to drop; the
    /// reading after it is kept (the en_1993_1_3_2006 Figure 8.6 shape).
    #[test]
    fn lone_closing_think_tag_at_line_start_keeps_the_reading() {
        let input = "</think>Figure 8.6 shows the birdsmouth joint.";
        assert_eq!(
            remove_thinking_tags(input),
            "Figure 8.6 shows the birdsmouth joint."
        );
    }

    /// The triangle notation gets the same treatment as the XML one.
    #[test]
    fn lone_closing_think_triangle_notation_drops_the_tail() {
        let input = "Keep terse.◁/think▷The column is 305 x 305.";
        assert_eq!(remove_thinking_tags(input), "The column is 305 x 305.");
    }

    /// Regression: paired tags are still stripped whole, and the lone-tag
    /// pass finds nothing left to cut.
    #[test]
    fn paired_think_tags_still_stripped_after_lone_tag_fix() {
        let input = "<think>reasoning here</think>--- Page 1 ---\n\nActual content";
        let expected = "--- Page 1 ---\n\nActual content";
        assert_eq!(remove_thinking_tags(input), expected);
    }

    /// False-positive guard: prose that names the think tag, or carries an
    /// opening tag with no closing partner, has no lone closing tag to cut
    /// and must survive untouched.
    #[test]
    fn prose_mentioning_think_without_a_closing_tag_is_untouched() {
        let input = "The think element wraps reasoning; an opening <think> tag starts it.";
        assert_eq!(remove_thinking_tags(input), input);
    }
}
