use toml_edit::{Item, TableLike};

pub(crate) fn branch_tables(item: &Item) -> Option<Vec<&dyn TableLike>> {
    if let Some(tables) = item.as_array_of_tables() {
        return Some(tables.iter().map(|table| -> &dyn TableLike { table }).collect());
    }
    item.as_array()?.iter().map(|value| value.as_inline_table().map(|table| -> &dyn TableLike { table })).collect()
}
