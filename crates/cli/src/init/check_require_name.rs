//! One evidence item given to init, checked against SPEC-land 10's name rule.

/// `item` is one name or alternatives split by '|', each passing land::is_evidence_name; refused otherwise, naming
/// `flag` and the whole item.
pub(crate) fn check_require_name(flag: &str, item: &str) -> Result<(), String> {
    if item.split('|').all(wuji_types::is_evidence_name) {
        return Ok(());
    }
    Err(format!("{flag} name {item:?}: a name is lowercase letters, digits and -, 1 to 40 characters"))
}
