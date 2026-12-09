//! item_alternatives: the one place in land an evidence item is split into its alternatives (SPEC-land 10 "The rule").
//! missing_items and evidence_items_text both read an item through it. item_alternatives_tests covers it.

/// The non-empty alternatives of `item`, split on `|`, in the order written. An item with no `|` is its own one
/// alternative; an empty item, or one of bars only, has none.
pub(crate) fn item_alternatives(item: &str) -> Vec<&str> {
    item.split('|').filter(|name| !name.is_empty()).collect()
}
