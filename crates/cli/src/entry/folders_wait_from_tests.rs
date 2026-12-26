// codechi:test zut
use std::ffi::OsStr;
#[cfg(unix)]
use std::os::unix::ffi::OsStrExt;
use std::time::Duration;

use super::folders_wait_from::folders_wait_from;

#[test]
fn folders_wait_from_reads_whole_seconds_saturating_else_120() {
    let rows: [(&str, Option<&OsStr>, Duration); 10] = [
        ("unset", None, Duration::from_secs(120)),
        ("zero", Some(OsStr::new("0")), Duration::from_secs(0)),
        ("seven", Some(OsStr::new("7")), Duration::from_secs(7)),
        ("letters", Some(OsStr::new("abc")), Duration::from_secs(120)),
        ("empty", Some(OsStr::new("")), Duration::from_secs(120)),
        ("leading space", Some(OsStr::new(" 5")), Duration::from_secs(120)),
        ("plus sign", Some(OsStr::new("+5")), Duration::from_secs(120)),
        ("minus sign", Some(OsStr::new("-1")), Duration::from_secs(120)),
        ("fraction", Some(OsStr::new("1.5")), Duration::from_secs(120)),
        ("overflow", Some(OsStr::new("99999999999999999999999")), Duration::from_secs(18446744073709551615)),
    ];
    for (name, value, expected) in rows {
        assert_eq!(folders_wait_from(value), expected, "row {name}");
    }
}

#[cfg(unix)]
#[test]
fn folders_wait_from_non_utf8_falls_back_to_120() {
    assert_eq!(folders_wait_from(Some(OsStr::from_bytes(&[0x35, 0xff]))), Duration::from_secs(120));
}
