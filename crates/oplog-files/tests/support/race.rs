// codechi:test zit
use std::io::{Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};

pub fn race(common: &Path, worker: &str) -> Vec<String> {
    let mut children = Vec::new();
    for id in ["first", "second"] {
        let child = Command::new(std::env::current_exe().unwrap())
            .args(["--ignored", "--exact", worker, "--nocapture"])
            .env("WUJI_FILES_RACE", common)
            .env("WUJI_FILES_ACTOR", id)
            .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped())
            .spawn().unwrap();
        children.push(child);
    }
    for child in &mut children {
        let mut ready = [0];
        child.stderr.as_mut().unwrap().read_exact(&mut ready).unwrap();
        assert_eq!(ready, *b"R");
    }
    for child in &mut children {
        child.stdin.take().unwrap().write_all(b"x").unwrap();
    }
    children.into_iter().map(|child| {
        let output = child.wait_with_output().unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        String::from_utf8(output.stdout).unwrap()
    }).collect()
}
