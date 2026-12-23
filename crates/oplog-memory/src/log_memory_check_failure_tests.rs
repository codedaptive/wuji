// codechi:test zut
use crate::{test_git::test_git, LogMemory};
use wuji_types::OplogError;

#[test]
fn check_failure() {
    for row in ["none_queued", "other_method", "queued_in_order"] {
        let git = test_git();
        let log = LogMemory::new(&git);
        match row {
            "none_queued" => {
                assert!(log.check_failure("x").is_ok(), "{row}");
                assert!(log.check_failure("x").is_ok(), "{row}");
            }
            "other_method" => {
                log.fail_once("other", OplogError::UnknownOp { op_id: "first".into() });
                assert!(log.check_failure("x").is_ok(), "{row}");
                assert!(matches!(log.check_failure("other"),
                    Err(OplogError::UnknownOp { op_id }) if op_id == "first"), "{row}");
            }
            "queued_in_order" => {
                log.fail_once("x", OplogError::UnknownOp { op_id: "first".into() });
                log.fail_once("x", OplogError::UnknownOp { op_id: "second".into() });
                assert!(matches!(log.check_failure("x"),
                    Err(OplogError::UnknownOp { op_id }) if op_id == "first"), "{row}");
                assert!(matches!(log.check_failure("x"),
                    Err(OplogError::UnknownOp { op_id }) if op_id == "second"), "{row}");
                assert!(log.check_failure("x").is_ok(), "{row}");
            }
            _ => unreachable!(),
        }
    }
}
