// codechi:test zut
use crate::{Answer, Memory};
use std::path::Path;
use std::time::Duration;
use wuji_api::Runner;
use wuji_types::ChildExit;

#[test]
fn set_answer_is_per_program_and_reusable() {
    let m = Memory::new();
    for (name, code) in [("/a", None), ("/b", Some(7))] {
        m.set_answer(Path::new(name), Answer::Exited { code, stderr: vec![255] });
    }
    for (name, want) in [("/a", None), ("/b", Some(7)), ("/a", None)] {
        let result = m.run(Path::new(name), &[], Path::new("/"), Duration::ZERO).unwrap();
        assert!(matches!(result, ChildExit::Exited { code, stderr } if code == want && stderr == [255]), "{name}");
    }
}
