pub fn case_facts_only(replies: &[String]) -> Result<String, String> {
    if replies.is_empty() { return Err("no reply to check".to_string()); }
    for text in replies {
        let lower = text.to_lowercase();
        let words: Vec<_> = lower.split(|c: char| !c.is_alphanumeric()).filter(|s| !s.is_empty()).collect();
        let test = words.iter().any(|w| w.starts_with("test"));
        let advice = words.iter().any(|w| *w == "ran" || ["run", "wait", "judg"].iter().any(|stem| w.starts_with(stem)));
        let named = words.iter().any(|w| matches!(*w, "zone" | "zones" | "request" | "requests"))
            || words.windows(2).any(|w| w[0] == "work" && matches!(w[1], "order" | "orders"));
        if (test && advice) || named { return Err(format!("reply contains non-VCS guidance: {text}")); }
    }
    Ok(format!("{} reply texts contain facts only", replies.len()))
}
