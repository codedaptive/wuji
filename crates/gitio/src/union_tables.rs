//! Three-way union of a named TOML array of tables. Use parser spans to copy the original text, including
//! comments, multiline strings and nested tables, without guessing where a table starts.

use std::collections::{BTreeMap, HashSet};
use toml_edit::ImDocument;

#[derive(Default)]
struct File<'a> {
    header: &'a str,
    order: Vec<String>,
    tables: BTreeMap<String, &'a str>,
}

fn parse<'a>(bytes: &'a [u8], name: &str) -> Result<File<'a>, String> {
    let text = std::str::from_utf8(bytes).map_err(|_| "expected UTF-8 TOML")?;
    let doc = ImDocument::parse(text).map_err(|_| "invalid TOML")?;
    let mut file = File {
        header: text,
        ..File::default()
    };
    let Some(item) = doc.get(name) else { return Ok(file) };
    let array = item
        .as_array_of_tables()
        .ok_or_else(|| format!("expected [[{name}]]"))?;
    let mut end = text.len();
    for index in (0..array.len()).rev() {
        let table = array.get(index).ok_or("missing table")?;
        let id = table
            .get("id")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .ok_or_else(|| format!("[[{name}]] needs a string id"))?;
        // Keep the file header separate. Between tables a section comment belongs to the following
        // table, so two additions with different comments do not both appear to edit the last base id.
        let mut start = table.span().ok_or("missing table span")?.start;
        if index != 0 {
            if let Some(prefix) = table.decor().prefix().and_then(|p| p.span()) {
                start = prefix.start;
            }
        }
        if file.tables.insert(id.into(), &text[start..end]).is_some() {
            return Err(format!("duplicate [[{name}]] id {id:?}"));
        }
        file.order.push(id.into());
        end = start;
    }
    // Unrelated sections after the first table cannot safely travel with one id.
    if doc
        .iter()
        .any(|(key, item)| key != name && item.span().is_some_and(|s| s.end > end))
    {
        return Err(format!("expected only [[{name}]] after the header"));
    }
    file.header = &text[..end];
    file.order.reverse();
    Ok(file)
}

pub(crate) fn union_tables(name: &str, base: &[u8], ours: &[u8], theirs: &[u8]) -> Result<String, String> {
    let (base, ours, theirs) = (parse(base, name)?, parse(ours, name)?, parse(theirs, name)?);
    if ours.header.trim_end() != theirs.header.trim_end() {
        return Err(format!("different headers before [[{name}]]"));
    }
    let mut out = ours.header.to_string();
    let mut emitted = HashSet::new();
    for id in base.order.iter().chain(&ours.order).chain(&theirs.order) {
        if !emitted.insert(id) {
            continue;
        }
        let original = base.tables.get(id).map(|s| s.trim());
        let table = match (ours.tables.get(id), theirs.tables.get(id)) {
            (None, None) => continue,
            (Some(one), None) | (None, Some(one)) => one,
            (Some(a), Some(b)) if a.trim() == b.trim() || Some(b.trim()) == original => a,
            (Some(a), Some(b)) if Some(a.trim()) == original => b,
            _ => return Err(format!("[[{name}]] id {id:?} changed differently on both sides")),
        };
        if !out.is_empty() && !out.ends_with('\n') {
            out.push('\n');
        }
        out.push_str(table);
    }
    parse(out.as_bytes(), name)?;
    Ok(out)
}

#[cfg(test)]
#[path = "union_tables_tests.rs"]
mod tests;
