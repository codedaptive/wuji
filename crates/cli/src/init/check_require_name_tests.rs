// codechi:test zut
//! check_require_name: SPEC-land 10's name rule, each refusal naming the flag and the item.

use super::check_require_name;

const RULE: &str = "a name is lowercase letters, digits and -, 1 to 40 characters";

#[test]
fn check_require_name_cases() {
    let forty = "a".repeat(40);
    let forty_one = "a".repeat(41);
    let rows: Vec<(&str, &str, Result<(), String>)> = vec![
        ("--require-land", "approval", Ok(())),
        ("--require-publish", "ccjin-proven", Ok(())),
        ("--require-land", "0-9", Ok(())),
        ("--require-land", "a|b", Ok(())),
        ("--require-publish", "ccjin-proven|g7-passed|comments-only", Ok(())),
        ("--require-land", "a|", Err(format!("--require-land name \"a|\": {RULE}"))),
        ("--require-land", "|a", Err(format!("--require-land name \"|a\": {RULE}"))),
        ("--require-land", "|", Err(format!("--require-land name \"|\": {RULE}"))),
        ("--require-land", "a||b", Err(format!("--require-land name \"a||b\": {RULE}"))),
        ("--require-land", "a|Bad", Err(format!("--require-land name \"a|Bad\": {RULE}"))),
        ("--require-land", forty.as_str(), Ok(())),
        ("--require-land", forty_one.as_str(), Err(format!("--require-land name \"{forty_one}\": {RULE}"))),
        ("--require-land", "", Err(format!("--require-land name \"\": {RULE}"))),
        ("--require-publish", "Upper", Err(format!("--require-publish name \"Upper\": {RULE}"))),
        ("--require-land", "a b", Err(format!("--require-land name \"a b\": {RULE}"))),
        ("--require-land", "a_b", Err(format!("--require-land name \"a_b\": {RULE}"))),
        ("--require-land", "é", Err(format!("--require-land name \"é\": {RULE}"))),
    ];
    for (flag, name, expected) in rows {
        assert_eq!(check_require_name(flag, name), expected, "{flag} {name:?}");
    }
}
