use std::slice::Iter;

use super::{init_flag_value, parse_zone_flag, InitRead};

pub(crate) fn read_list_flag(flag: &str, words: &mut Iter<'_, String>, read: &mut InitRead) -> Result<bool, String> {
    match flag {
        "--replace" if read.replace => return Err("--replace is given twice".to_string()),
        "--replace" => read.replace = true,
        "--zone" => parse_zone_flag(&mut read.zones, &init_flag_value(flag, words.next())?, flag)?,
        "--root-file" => read.root_files.push(init_flag_value(flag, words.next())?),
        "--build-dir" => read.build_dirs.push(init_flag_value(flag, words.next())?),
        "--formatter" => read.formatter.push(init_flag_value(flag, words.next())?),
        _ => return Ok(false),
    }
    Ok(true)
}
