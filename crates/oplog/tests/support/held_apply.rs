use super::Fixture;
use std::io::{BufRead, BufReader};
use std::process::{Child, ChildStdout, ExitStatus, Stdio};
use testkit::test_child;

pub struct HeldApply {
    pub child: Child,
    _stdout: BufReader<ChildStdout>,
}

impl HeldApply {
    pub fn release(mut self) -> ExitStatus {
        drop(self.child.stdin.take());
        self.child.wait().unwrap()
    }
}

pub fn held_apply(fixture: &Fixture) -> HeldApply {
    let mut child = test_child("oplog_lock::held_apply_worker").unwrap()
        .env("WUJI_TEST_REPO", &fixture.repo.path)
        .env("WUJI_TEST_OLD", fixture.objects[0].as_str())
        .env("WUJI_TEST_NEW", fixture.objects[1].as_str())
        .env("WUJI_TEST_FOREIGN", fixture.objects[2].as_str())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn().unwrap();
    let mut stdout = BufReader::new(child.stdout.take().unwrap());
    loop {
        let mut line = String::new();
        assert_ne!(stdout.read_line(&mut line).unwrap(), 0, "worker exited before its step");
        if line.contains("WUJI_HELD_APPLY_STEP") {
            break;
        }
    }
    HeldApply { child, _stdout: stdout }
}
