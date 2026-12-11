//! init's --moot or --moot-off, read into the set parse_init_args keeps.

use std::collections::BTreeSet;

/// Ok(true) when `flag` is --moot or --moot-off and was read into `given`; Ok(false), with nothing read, for any
/// other. Neither takes a value; the same one a second time is refused.
pub(crate) fn read_moot_flag(flag: &str, given: &mut BTreeSet<String>) -> Result<bool, String> {
    if !matches!(flag, "--moot" | "--moot-off") {
        return Ok(false);
    }
    if !given.insert(flag.to_string()) {
        return Err(format!("{flag} is given twice"));
    }
    Ok(true)
}
