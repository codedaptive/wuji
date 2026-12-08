//! evidence_items_text: how a list of evidence items reads in an answer (SPEC-land 10 "In text"), the one place
//! its separators are chosen. evidence_items_text_tests covers it.

/// Each item reads by its non-empty names: two or more read `one of <a>, <b>` (alternatives, in order), one reads
/// as that plain name, none reads as written. The items are joined by "; " when any has alternatives, so an
/// item's own commas stay readable, else by ", ".
pub fn evidence_items_text(items: &[String]) -> String {
    let separator = if items.iter().any(|item| names(item).len() > 1) { "; " } else { ", " };
    items.iter().map(|item| item_text(item)).collect::<Vec<String>>().join(separator)
}

fn names(item: &str) -> Vec<&str> {
    item.split('|').filter(|name| !name.is_empty()).collect()
}

fn item_text(item: &str) -> String {
    match names(item).as_slice() {
        [] => item.to_string(),
        [name] => name.to_string(),
        alternatives => format!("one of {}", alternatives.join(", ")),
    }
}
