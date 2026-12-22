// codechi:test zit
//! decode_set_aside_record: a record read back as written, and every other text refused with what is wrong
//! (SPEC-folders WO-folders-8 "Set aside").

use std::path::PathBuf;

use super::{decode_set_aside_record, encode_set_aside_record, SetAsideRecord};

#[test]
fn decode_set_aside_record_reads_back_what_encode_wrote() {
    // (op id, key, folder, set-aside path)
    let rows = [
        ("18f2-3a-0", "folder-remove:/vol/zones/r1", "/vol/zones/r1", "/vol/zones/.r1.wuji-set-aside.18f2-3a-0"),
        ("id", "keep: z r 2", "/a b/r 1", "/a b/.r 1.wuji-set-aside.n"),
        ("id", "a:b:c d", "/vol/r:1", "/vol/.r:1.wuji-set-aside.x"),
        ("id", "", "r1", ".r1.wuji-set-aside.x"),
        ("id", " key with spaces ", "/x", "/.x.wuji-set-aside.y"),
    ];
    for (op_id, key, folder, set_aside) in rows {
        let record = SetAsideRecord {
            op_id: op_id.to_string(),
            key: key.to_string(),
            folder: PathBuf::from(folder),
            set_aside: PathBuf::from(set_aside),
        };
        let text = encode_set_aside_record(&record).unwrap_or_else(|| panic!("{key:?} encodes"));
        assert_eq!(decode_set_aside_record(&text), Ok(record), "{key:?}");
    }
}

#[test]
fn decode_set_aside_record_refuses_any_other_text() {
    // (case, text, why expected)
    let rows = [
        ("empty", "", "the record does not end with a line break"),
        ("no final line break", "op_id a\nkey b\nfolder /c\nset_aside /d", "the record does not end with a line break"),
        ("three lines", "op_id a\nkey b\nfolder /c\n", "the record has 3 lines, not 4"),
        ("five lines", "op_id a\nkey b\nfolder /c\nset_aside /d\n\n", "the record has 5 lines, not 4"),
        ("fields out of order", "key b\nop_id a\nfolder /c\nset_aside /d\n", "line 1 does not start with `op_id `"),
        ("no space after the field", "op_id a\nkey b\nfolder\nset_aside /d\n", "line 3 does not start with `folder `"),
        ("another field name", "op_id a\nkey b\nfolder /c\nset_asideX /d\n", "line 4 does not start with `set_aside `"),
        ("a field in upper case", "op_id a\nKEY b\nfolder /c\nset_aside /d\n", "line 2 does not start with `key `"),
    ];
    for (case, text, why) in rows {
        assert_eq!(decode_set_aside_record(text), Err(why.to_string()), "{case}");
    }
}
