use crate::{json::check, observe::peer, support::{raw, write, write_vanish_shim, Fixture}};
use std::panic;
use wuji_api::GitRepo;

#[test]
fn status_skips_a_listed_folder_gone_at_its_read() {
    let mut failures = Vec::new();
    for (name, recorded, remove_with_git) in [
        ("record-less, directory removed", false, false),
        ("record-less, worktree removed", false, true),
        ("recorded, worktree removed", true, true),
        ("recorded, directory removed", true, false),
    ] {
        let result = panic::catch_unwind(|| {
            let f = Fixture::new();
            f.save_topic();
            let live = peer(&f, "live-peer", &["src".into(), "sub".into()]);
            write(&live, "src/file", b"live peer work\n");
            check(f.command(&live, &["--json", "save", "Save live peer"]).output().unwrap(), "save", 0, "saved");
            let target = if recorded {
                peer(&f, "gone-peer", &["sub".into()])
            } else {
                let path = f.root.join("detached");
                raw(&f.git, &["worktree", "add", "--detach", path.to_str().unwrap()]);
                path
            };
            let target = target.canonicalize().unwrap();
            let mut command = f.command(&f.request, &["--json", "status"]);
            let marker = write_vanish_shim(&mut command, &f.root, f.git.repo(), &target, remove_with_git, 1);
            let output = command.output().unwrap();
            assert!(marker.exists(), "shim did not fire");
            assert!(!target.exists(), "target still exists");
            let report = check(output, "status", 0, "saved");
            assert_eq!(report.strings("overlaps"), &["live-peer"]);
            assert_eq!(report.strings("overlap_paths"), &["src/file"]);
        });
        if let Err(error) = result {
            let detail = error.downcast_ref::<String>().map(String::as_str)
                .or_else(|| error.downcast_ref::<&str>().copied()).unwrap_or("non-string panic");
            failures.push(format!("{name}: {detail}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
