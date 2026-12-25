pub(crate) fn item_alternatives(item: &str) -> Vec<&str> {
    item.split('|').filter(|name| !name.is_empty()).collect()
}
