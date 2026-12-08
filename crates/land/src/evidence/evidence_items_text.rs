//! evidence_items_text: how a list of evidence items reads in an answer (SPEC-land 10 "In text"), the one place
//! its separators are chosen. evidence_items_text_tests covers it.

/// Each item reads as itself, or `one of <a>, <b>` when it has `|` (its non-empty alternatives in order). The items
/// are joined by "; " when any has `|`, so an item's own commas stay readable, else by ", ".
pub fn evidence_items_text(items: &[String]) -> String {
    let separator = if items.iter().any(|item| item.contains('|')) { "; " } else { ", " };
    items.iter().map(|item| item_text(item)).collect::<Vec<String>>().join(separator)
}

fn item_text(item: &str) -> String {
    if !item.contains('|') {
        return item.to_string();
    }
    let names: Vec<&str> = item.split('|').filter(|name| !name.is_empty()).collect();
    format!("one of {}", names.join(", "))
}
