//! missing_items: the one rule for an evidence item (SPEC-land 10 "The rule"): which items a set of readable names
//! leaves unheld. missing_items_tests covers it.

/// Each of `items`, as written and in their order, that does not hold for `readable`. An item is split on `|` and
/// holds when any non-empty alternative equals a name in `readable`; an empty alternative never holds.
pub fn missing_items(items: &[String], readable: &[String]) -> Vec<String> {
    items
        .iter()
        .filter(|item| !item.split('|').any(|name| !name.is_empty() && readable.iter().any(|r| r == name)))
        .cloned()
        .collect()
}
