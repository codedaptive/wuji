use std::collections::BTreeMap;
use std::slice::Iter;

use super::init_flag_value;

pub(crate) fn read_once_flag(
    flag: &str,
    words: &mut Iter<'_, String>,
    once: &mut BTreeMap<String, String>,
) -> Result<bool, String> {
    match flag {
        "--origin" | "--integration" | "--remote" | "--cap-bytes" | "--floor-bytes" | "--formatter-timeout"
        | "--checkpoint-remote" => {
            let value = init_flag_value(flag, words.next())?;
            if once.insert(flag.to_string(), value).is_some() {
                return Err(format!("{flag} is given twice"));
            }
            Ok(true)
        }
        _ => Ok(false),
    }
}
