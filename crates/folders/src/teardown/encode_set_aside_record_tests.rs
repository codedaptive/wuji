// codechi:test zit
//! encode_set_aside_record: the four lines exactly, and None for a value that could not be read back
//! (SPEC-folders WO-folders-8 "Set aside").

use std::path::PathBuf;

use super::{encode_set_aside_record, SetAsideRecord};

fn record(op_id: &str, key: &str, folder: PathBuf, set_aside: PathBuf) -> SetAsideRecord {
    SetAsideRecord {
        op_id: op_id.to_string(),
        key: key.to_string(),
        folder,
        set_aside,
    }
}

#[test]
fn encode_set_aside_record_writes_four_lines_or_none() {
    let folder = || PathBuf::from("/vol/zones/r1");
    let aside = || PathBuf::from("/vol/zones/.r1.wuji-set-aside.abc");
    // (case, the record, the text expected)
    let rows: Vec<(&str, SetAsideRecord, Option<&str>)> = vec![
        (
            "a remove",
            record("18f2-3a-0", "folder-remove:/vol/zones/r1", folder(), aside()),
            Some(
                "op_id 18f2-3a-0\nkey folder-remove:/vol/zones/r1\nfolder /vol/zones/r1\n\
                 set_aside /vol/zones/.r1.wuji-set-aside.abc\n",
            ),
        ),
        (
            "spaces kept as they are",
            record("id", "keep: z r 2", PathBuf::from("/a b/r 1"), PathBuf::from("/a b/.r 1.wuji-set-aside.n")),
            Some("op_id id\nkey keep: z r 2\nfolder /a b/r 1\nset_aside /a b/.r 1.wuji-set-aside.n\n"),
        ),
        ("a line break in the key", record("id", "k\nop_id x", folder(), aside()), None),
        ("a carriage return in the op id", record("id\r", "k", folder(), aside()), None),
        ("a line break in the folder", record("id", "k", PathBuf::from("/vol/r\n1"), aside()), None),
        ("a line break in the set-aside path", record("id", "k", folder(), PathBuf::from("/vol/.r\n1")), None),
    ];
    for (case, record, expected) in rows {
        assert_eq!(encode_set_aside_record(&record).as_deref(), expected, "{case}");
    }
}

#[cfg(unix)]
#[test]
fn encode_set_aside_record_is_none_for_a_path_not_utf8() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    let not_utf8 = PathBuf::from(OsStr::from_bytes(b"/vol/r\xff"));
    let ok = PathBuf::from("/vol/r1");
    // (case, the record)
    let rows = [
        ("the folder", record("id", "k", not_utf8.clone(), ok.clone())),
        ("the set-aside path", record("id", "k", ok, not_utf8)),
    ];
    for (case, record) in rows {
        assert_eq!(encode_set_aside_record(&record), None, "{case}");
    }
}
