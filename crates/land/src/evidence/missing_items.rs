//! missing_items: the one rule for an evidence item (SPEC-land 10 "The rule"): which items a set of readable names
//! leaves unheld. missing_items_tests covers it.

use super::item_alternatives;

/// Each of `items`, as written and in their order, that does not hold for `readable`. An item is split on `|` and
/// holds when any non-empty alternative equals a name in `readable`; an empty alternative never holds.
pub fn missing_items(items: &[String], readable: &[String]) -> Vec<String> {
    items
        .iter()
        .filter(|item| !item_alternatives(item).iter().any(|name| readable.iter().any(|r| r == name)))
        .cloned()
        .collect()
}
