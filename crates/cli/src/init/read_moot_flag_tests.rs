// codechi:test zut
//! read_moot_flag: --moot and --moot-off are read with no value, a repeat is refused, any other flag is left unread.
//! Unit test: read_moot_flag is pure.

use std::collections::BTreeSet;

use super::read_moot_flag;

#[test]
fn moot_flags_are_read_once_and_others_are_not() {
    let rows = [
        ("--moot", vec![], Ok(true), vec!["--moot"]),
        ("--moot-off", vec![], Ok(true), vec!["--moot-off"]),
        ("--moot-off", vec!["--moot"], Ok(true), vec!["--moot", "--moot-off"]),
        ("--moot", vec!["--moot"], Err("--moot is given twice".to_string()), vec!["--moot"]),
        ("--moot-off", vec!["--moot-off"], Err("--moot-off is given twice".to_string()), vec!["--moot-off"]),
        ("--receipts-none", vec![], Ok(false), vec![]),
    ];
    for (flag, before, answer, after) in rows {
        let mut given: BTreeSet<String> = before.iter().map(|f| f.to_string()).collect();
        let read = read_moot_flag(flag, &mut given);
        let given: Vec<&str> = given.iter().map(String::as_str).collect();
        assert_eq!((read, given), (answer, after), "{flag} after {before:?}");
    }
}
