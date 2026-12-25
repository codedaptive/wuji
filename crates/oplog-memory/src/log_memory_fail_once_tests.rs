use crate::{test_git::test_git, LogMemory};
use wuji_api::LogOps;
use crate::test_op::test_op;
use wuji_types::OplogError;

#[test]
fn fail_once() {
    for method in ["apply", "apply_protected", "apply_with_values", "apply_protected_with_values",
        "apply_protected_with_step", "recover", "open_intent", "read_op_log", "read_valued_log"] {
        let git = test_git();
        let log = LogMemory::new(&git);
        let op = test_op(&git);
        log.fail_once(method, OplogError::UnknownOp { op_id: "missing".into() });
        if method != "read_op_log" {
            assert!(log.read_op_log().unwrap().records.is_empty());
        }
        let call = || match method {
            "apply" => log.apply(&op).map(drop),
            "apply_protected" => log.apply_protected(&op, &[]).map(drop),
            "apply_with_values" => log.apply_with_values(&op, &[]).map(drop),
            "apply_protected_with_values" => log.apply_protected_with_values(&op, &[], &[]).map(drop),
            "apply_protected_with_step" => log.apply_protected_with_step(&op, &[], &[], || Ok(())).map(drop),
            "recover" => log.recover().map(drop).map_err(|stop| {
                assert!(stop.closed.is_empty(), "recover");
                stop.error
            }),
            "open_intent" => log.open_intent("op-1").map(drop),
            "read_op_log" => log.read_op_log().map(drop),
            _ => log.read_valued_log().map(drop),
        };
        assert!(matches!(call(), Err(OplogError::UnknownOp { op_id }) if op_id == "missing"), "{method}");
        assert!(log.read_valued_log().unwrap().records.is_empty(), "{method}");
        assert!(call().is_ok(), "{method}");
    }
}
