// codechi:test zut
use wuji_types::{LockError, LockRecord};
use super::decode_lock_record;

#[test]
fn decodes_literal() {
    for (extra, start) in [("", None), ("start=0\n", Some(0)), ("start=18446744073709551615\n", Some(u64::MAX))] {
        let text = format!("pid=4242\nhost=Build-Mac\nkey=a=b\nsince=1763030400\n{extra}");
        assert_eq!(decode_lock_record(&text).unwrap(), LockRecord {
            pid: 4242, host: "Build-Mac".into(), key: "a=b".into(), since: 1763030400, start,
        });
    }
}

#[test]
fn refuses_malformed_text() {
    for text in [
        "", "pid=1\nhost=h\nsince=2\n", "pid=1\npid=1\nhost=h\nkey=k\n",
        "host=h\npid=1\nkey=k\nsince=2\n", "pid=1\nhost=h\nkey=k\nsince=2\nmore=x\n",
        "pid=1\nhost=h\nkey=k\nsince=2\n\n", "pid=1\nhost=h\nkey=k\nsince=2",
        "pid=abc\nhost=h\nkey=k\nsince=2\n", "pid=-1\nhost=h\nkey=k\nsince=2\n",
        "pid=+1\nhost=h\nkey=k\nsince=2\n", "pid=4294967296\nhost=h\nkey=k\nsince=2\n",
        "pid= 1\nhost=h\nkey=k\nsince=2\n", "pid=\nhost=h\nkey=k\nsince=2\n",
        "pid=1\nhost=h\nkey=k\nsince=18446744073709551616\n", "pid=1\nhost=h\nkey=k\nsince=-2\n",
        "pid=1\nhost=\nkey=k\nsince=2\n", "pid=1\nhost=h\nkey=\nsince=2\n",
        "pid=1\nhost\nkey=k\nsince=2\n", "pid=1\nhost=h\r\nkey=k\nsince=2\n",
    ] {
        assert!(matches!(decode_lock_record(text), Err(LockError::Malformed { path: None, .. })), "{text:?}");
    }
    for bad in ["", "-1", "01", "18446744073709551616", "1\nstart=2", "2\nother=3"] {
        let text = format!("pid=1\nhost=h\nkey=k\nsince=2\nstart={bad}\n");
        assert!(matches!(decode_lock_record(&text), Err(LockError::Malformed { .. })), "{bad:?}");
    }
}
