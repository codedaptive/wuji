// codechi:test zut
use std::error::Error;
use std::io::ErrorKind;
use std::path::PathBuf;

use crate::{OplogError, RecoverStopped};

#[test]
fn recover_stopped_source_is_the_error() {
    let stopped = RecoverStopped {
        closed: Vec::new(),
        error: OplogError::Io {
            path: PathBuf::from("/repo/.git/wuji/oplog.jsonl"),
            source: std::io::Error::new(ErrorKind::PermissionDenied, "denied here"),
        },
    };
    let source = stopped.source().unwrap().downcast_ref::<OplogError>().unwrap();
    assert!(std::ptr::eq(source, &stopped.error));
    match source {
        OplogError::Io { path, source } => {
            assert_eq!(path, &PathBuf::from("/repo/.git/wuji/oplog.jsonl"));
            assert_eq!(source.kind(), ErrorKind::PermissionDenied);
            assert_eq!(source.to_string(), "denied here");
        }
        other => panic!("expected the Io OplogError: {other:?}"),
    }
    let inner = source.source().unwrap().downcast_ref::<std::io::Error>().unwrap();
    assert_eq!(inner.kind(), ErrorKind::PermissionDenied);
    assert_eq!(inner.to_string(), "denied here");
}
