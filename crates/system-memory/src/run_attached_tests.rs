// codechi:test zut
use crate::{Answer, Memory, Method};
use std::io::ErrorKind;
use std::path::Path;
use wuji_api::Runner;
use wuji_types::ChildEnd;

#[test]
fn run_attached_checks_once_then_uses_the_program_answer() {
    let m = Memory::new();
    m.set_answer(Path::new("/no-code"), Answer::Exited { code: None, stderr: vec![1] });
    m.fail_once(Method::RunAttached, ErrorKind::PermissionDenied.into());
    for (program, expected) in [
        ("/no-code", Err(ErrorKind::PermissionDenied)),
        ("/unset", Err(ErrorKind::NotFound)),
        ("/no-code", Ok(ChildEnd::NoCode)),
    ] {
        let result = m.run_attached(Path::new(program), &[], Path::new("/dir"), None);
        assert_eq!(result.map_err(|e| e.kind()), expected, "{program}");
    }
}
