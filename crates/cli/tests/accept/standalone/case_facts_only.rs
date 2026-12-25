pub fn case_facts_only(replies: &[String]) -> Result<String, String> {
    if replies.is_empty() { return Err("no reply to check".to_string()); }
    for text in replies {
        let lower = text.to_lowercase();
        let words: Vec<_> = lower.split(|c: char| !c.is_alphanumeric()).filter(|s| !s.is_empty()).collect();
        let test = words.iter().any(|w| *w == "test" || *w == "tests");
        let advice = words.iter().any(|w| matches!(*w, "run" | "wait" | "judge"));
        let named = words.windows(2).any(|w| matches!(w[0], "zone" | "request") && !w[1].is_empty())
            || words.windows(2).any(|w| w == ["work", "order"]);
        if (test && advice) || named { return Err(format!("reply contains non-VCS guidance: {text}")); }
    }
    Ok(format!("{} reply texts contain facts only", replies.len()))
}
