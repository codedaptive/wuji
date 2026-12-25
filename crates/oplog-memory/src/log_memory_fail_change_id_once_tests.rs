use crate::{test_git::test_git, LogMemory};
use std::io::ErrorKind;
use wuji_api::LogOps;
use wuji_types::{ChangeId, ChangeIdError};

#[test]
fn fail_change_id_once() {
    for (case, fault) in [
        ("fault clears without advancing the change id", true),
        ("fault does not advance the shared op id", true),
        ("without a fault change ids advance", false),
    ] {
        let git = test_git();
        let log = LogMemory::new(&git);
        if fault {
            log.fail_change_id_once(ChangeIdError::Random {
                source: std::io::Error::from(ErrorKind::Other),
            });
            assert!(matches!(log.new_change_id(),
                Err(ChangeIdError::Random { source }) if source.kind() == ErrorKind::Other), "{case}");
        }
        match case {
            "fault clears without advancing the change id" | "without a fault change ids advance" => {
                assert!(matches!(log.new_change_id(), Ok(id) if id ==
                    ChangeId::from_bytes([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1])), "{case}");
                if !fault {
                    assert!(matches!(log.new_change_id(), Ok(id) if id ==
                        ChangeId::from_bytes([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 2])), "{case}");
                }
            }
            "fault does not advance the shared op id" => {
                assert_eq!(log.new_op_id(), "memory-op-1", "{case}");
            }
            _ => unreachable!("{case}"),
        }
    }
}
