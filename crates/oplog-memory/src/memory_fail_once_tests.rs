// codechi:test zut
use crate::Memory;
use std::path::Path;
use crate::Failure;
use std::io::ErrorKind;
use wuji_types::{LockError, OplogError};

#[test]
fn fail_once() {
    let memory = Memory::new(Path::new("repo/common"));
    let store = memory.store();
    let log_error = || OplogError::UnknownOp { op_id: "x".into() };
    let lock_error = || LockError::BadName("y".into());
    memory.fail_once(Failure::LogRead(log_error()));
    memory.fail_once(Failure::LockRead(lock_error()));
    assert!(store.locks.publish("n", "held").unwrap());
    assert!(matches!(store.log.read(), Err(OplogError::UnknownOp { op_id }) if op_id == "x"));
    assert_eq!(store.log.read().unwrap(), None);
    assert!(matches!(store.locks.read("n"), Err(LockError::BadName(s)) if s == "y"));
    assert_eq!(store.locks.read("n").unwrap().as_deref(), Some("held"));

    memory.fail_once(Failure::Append(log_error()));
    assert!(matches!(store.log.append(b"bad"), Err(OplogError::UnknownOp { .. })));
    assert_eq!(memory.log_bytes(), None);
    store.log.append(b"ok").unwrap();
    memory.fail_once(Failure::ReadBack(log_error()));
    assert!(matches!(store.log.read_back(&mut |_| true), Err(OplogError::UnknownOp { .. })));
    assert!(store.log.read_back(&mut |_| true).is_ok());

    memory.fail_once(Failure::Publish(lock_error()));
    assert!(matches!(store.locks.publish("m", "bad"), Err(LockError::BadName(_))));
    assert!(store.locks.publish("m", "ok").unwrap());
    memory.fail_once(Failure::Remove(lock_error()));
    assert!(matches!(store.locks.remove("m"), Err(LockError::BadName(_))));
    assert!(store.locks.remove("m").unwrap());
    memory.fail_once(Failure::List(lock_error()));
    assert!(matches!(store.locks.list(), Err(LockError::BadName(_))));
    assert_eq!(store.locks.list().unwrap(), ["n"]);

    memory.fail_once(Failure::HostName(lock_error()));
    assert!(matches!(store.process.host_name(), Err(LockError::BadName(_))));
    assert!(store.process.host_name().is_ok());
    memory.fail_once(Failure::Fill(ErrorKind::Interrupted.into()));
    assert_eq!(store.entropy.fill(&mut [0]).unwrap_err().kind(), ErrorKind::Interrupted);
    assert!(store.entropy.fill(&mut [0]).is_ok());
}
