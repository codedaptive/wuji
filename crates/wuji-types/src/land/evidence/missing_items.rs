use super::item_alternatives::item_alternatives;

pub fn missing_items(items: &[String], readable: &[String]) -> Vec<String> {
    items
        .iter()
        .filter(|item| !item_alternatives(item).iter().any(|name| readable.iter().any(|r| r == name)))
        .cloned()
        .collect()
}
