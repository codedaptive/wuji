use wuji_types::{JsonValue, MergeRules};

use super::{add_union_table, take_members, take_name};

pub(super) fn decode_merge(slot: Option<JsonValue>) -> Result<MergeRules, String> {
    let mut rules = MergeRules::default();
    let Some(value) = slot else { return Ok(rules) };
    let [tables] = take_members(value, ["union_tables"], "merge")?;
    let Some(JsonValue::Object(pairs)) = tables else {
        return Err("merge.union_tables needs an object".into());
    };
    for (file, value) in pairs {
        let table = take_name(Some(value), &format!("merge.union_tables.{file}"))?;
        add_union_table(&mut rules, &file, &table)?;
    }
    Ok(rules)
}
