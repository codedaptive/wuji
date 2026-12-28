use std::collections::{BTreeMap, BTreeSet};
use std::slice::Iter;

use super::{check_save_pattern, init_flag_value};

pub(crate) fn read_rule_flag(
    flag: &str,
    words: &mut Iter<'_, String>,
    lists: &mut BTreeMap<String, Vec<String>>,
    nones: &mut BTreeSet<String>,
) -> Result<bool, String> {
    match flag {
        "--save-refuse" | "--receipts" => {
            let pattern = init_flag_value(flag, words.next())?;
            check_save_pattern(flag, &pattern)?;
            lists.entry(flag.to_string()).or_default().push(pattern);
        }
        "--save-refuse-none" | "--receipts-none" => {
            if !nones.insert(flag.to_string()) {
                return Err(format!("{flag} is given twice"));
            }
        }
        _ => return Ok(false),
    }
    Ok(true)
}
