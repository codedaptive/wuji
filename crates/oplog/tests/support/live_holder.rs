use std::io::Read;
use std::process::{Child, ExitStatus, Stdio};

pub struct LiveHolder {
    pub child: Child,
}

impl LiveHolder {
    pub fn pid(&self) -> u32 {
        self.child.id()
    }

    pub fn release(mut self) -> ExitStatus {
        drop(self.child.stdin.take());
        self.child.wait().unwrap()
    }
}

impl Drop for LiveHolder {
    fn drop(&mut self) {
        if matches!(self.child.try_wait(), Ok(None)) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

pub fn live_holder() -> LiveHolder {
    let child = testkit::test_child("support::live_holder::live_holder_worker")
        .unwrap()
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    LiveHolder { child }
}

#[test]
#[ignore]
fn live_holder_worker() {
    std::io::stdin().read_to_end(&mut Vec::new()).unwrap();
}
