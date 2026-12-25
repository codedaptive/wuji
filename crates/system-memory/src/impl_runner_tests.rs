// codechi:test zut
use crate::{Answer, Memory};
use std::path::Path;
use std::time::Duration;
use wuji_api::Runner;
use wuji_types::ChildExit;
#[test]
fn run_unset_program() {
    let result = Memory::new().run(Path::new("/missing"), &[], Path::new("/"), Duration::ZERO);
    assert_eq!(result.unwrap_err().kind(), std::io::ErrorKind::NotFound);
}

#[test]
fn run_timeout_answers_the_calls_limit() {
    let m = Memory::new();
    m.set_answer(Path::new("/slow"), Answer::TimedOut { stderr: vec![9] });
    let result = m.run(Path::new("/slow"), &[], Path::new("/"), Duration::from_secs(5)).unwrap();
    let ChildExit::TimedOut { limit, stderr } = result else {
        panic!("expected timeout");
    };
    assert_eq!(limit, Duration::from_secs(5));
    assert_eq!(stderr, [9]);
}

#[test]
fn run_signal_answers_exited_with_no_code_and_no_stderr() {
    let m = Memory::new();
    m.set_answer(Path::new("/killed"), Answer::Signal(9));
    let result = m.run(Path::new("/killed"), &[], Path::new("/"), Duration::from_secs(5)).unwrap();
    let ChildExit::Exited { code, stderr } = result else {
        panic!("expected exited");
    };
    assert_eq!(code, None);
    assert!(stderr.is_empty());
}
