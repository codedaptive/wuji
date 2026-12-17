// codechi:test rit
use std::fs;
use super::set_aside_support::Fixture;
use crate::json;

#[test]
fn set_aside_remove_refuses_git_only_change_and_repeat() {
    let f = Fixture::new(false);
    let file = f.request.join("src/build/tracked");
    fs::write(&file, "changed\n").unwrap();
    // The first run and the repeat are answered alike: folders refuses the step again on the repeat.
    for _ in 0..2 {
        let out = f.run(&f.repo.path, &["folder", "remove", f.request.to_str().unwrap()]);
        let report = json::read(out, "folder", 5);
        let lines = report.lines();
        let line = format!("{} was not removed: local changes are in the way at src/build/tracked", f.request.display());
        assert!(lines.contains(&line), "{lines}");
        assert!(report.text("next").contains("move what the step names out of the way"));
        assert_eq!(fs::read(&file).unwrap(), b"changed\n");
    }
}

#[test]
fn set_aside_drop_refuses_git_only_change() {
    let f = Fixture::new(false);
    f.attempts();
    let attempt = f.tries.join("try-1");
    let file = attempt.join("src/build/tracked");
    fs::write(&file, "changed\n").unwrap();
    for _ in 0..2 {
        let out = f.run(&f.request, &["folder", "drop"]);
        let report = json::read(out, "folder", 5);
        let lines = report.lines();
        let line = format!("ccwuji folder drop: {} was not removed: local changes are in the way at src/build/tracked", attempt.display());
        assert!(lines.lines().any(|actual| actual == line), "{lines}");
        assert!(report.text("next").contains("move what the step names out of the way"));
        assert_eq!(fs::read(&file).unwrap(), b"changed\n");
    }
}
