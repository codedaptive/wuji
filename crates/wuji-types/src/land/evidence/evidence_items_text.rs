use super::item_alternatives::item_alternatives;

pub fn evidence_items_text(items: &[String]) -> String {
    let separator = if items.iter().any(|item| item_alternatives(item).len() > 1) { "; " } else { ", " };
    items.iter().map(|item| item_text(item)).collect::<Vec<String>>().join(separator)
}

fn item_text(item: &str) -> String {
    match item_alternatives(item).as_slice() {
        [] => item.to_string(),
        [name] => name.to_string(),
        alternatives => format!("one of {}", alternatives.join(", ")),
    }
}
