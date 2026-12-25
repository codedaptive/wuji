use crate::{json::check, support::{raw, setup, write_fixture_rule, write_vanish_shim, Fixture, ZoneConfig, ZONE}};
use std::{panic, time::Duration};
use wuji_api::{GitRefs, GitRepo};

#[test]
fn after_publish_skips_a_listed_folder_gone_at_its_read() {
    let mut failures = Vec::new();
    for (name, recorded, remove_with_git, zone_folder, at) in [
        ("record-less, directory removed", false, false, false, 1),
        ("record-less, worktree removed", false, true, false, 1),
        ("recorded request folder, worktree removed", true, true, false, 1),
        ("zone folder, worktree removed at its pause read", false, true, true, 2),
    ] {
        let result = panic::catch_unwind(|| {
            let f = Fixture::new();
            let mut config = f.init_args.clone();
            config.root_files.push("check.receipt".into());
            write_fixture_rule(f.git.repo(), &config, &["--require-none", "--receipts", "check.receipt"]).unwrap();
            raw(&f.git, &["checkout", "-q", "--detach"]);
            let base = f.commit(&f.base, &[("check.receipt", b"base\n")], "receipt base\n");
            raw(&f.git, &["update-ref", "refs/heads/main", base.as_str()]);
            raw(&f.git, &["update-ref", "refs/heads/integration", base.as_str()]);
            for folder in [&f.request, &f.zone] {
                if zone_folder && folder == &f.zone { continue; }
                raw(&f.git, &["worktree", "unlock", folder.to_str().unwrap()]);
                raw(&f.git, &["worktree", "remove", folder.to_str().unwrap()]);
            }
            config.zones.insert("peer".into(), ZoneConfig { paths: vec!["src".into(), "sub".into()] });
            write_fixture_rule(f.git.repo(), &config, &["--require-none", "--receipts", "check.receipt"]).unwrap();
            let core = f.commit(&base, &[("check.receipt", b"origin\n")], "published receipt\n");
            let peer = f.commit(&base, &[("check.receipt", b"peer\n")], "peer receipt\n");
            raw(&f.git, &["update-ref", ZONE, core.as_str()]);
            raw(&f.git, &["update-ref", "refs/heads/zone/peer", peer.as_str()]);
            let squash = check(f.command(f.git.repo(), &["--json", "--actor", "receipt-test", "squash", "core"]).output().unwrap(),
                "squash", 0, "squashed");
            check(f.command(f.git.repo(), &["--json", "--actor", "receipt-test", "land", squash.text("commit")]).output().unwrap(),
                "land", 0, "landed");
            check(f.command(f.git.repo(), &["--json", "--actor", "receipt-test", "publish", "--no-push"]).output().unwrap(),
                "publish", 0, "published");
            let target = if zone_folder {
                f.zone.clone()
            } else if recorded {
                let folder = f.root.join("gone-request");
                oplog::recover(&f.git, &f.common).unwrap();
                let files = oplog::Files::at(&f.common);
                let log = oplog::Log::new(&f.git, files.store());
                folders::make_request_folder_waiting(&setup(&f.git, &folder), &log, "peer", "gone-request", &["src".into()], wuji_types::LockWait { bound: Duration::ZERO, notify: &|_, _| {} }).unwrap();
                folder
            } else {
                let folder = f.root.join("detached");
                raw(&f.git, &["worktree", "add", "--detach", folder.to_str().unwrap()]);
                folder
            };
            let target = target.canonicalize().unwrap();
            let mut command = f.command(f.git.repo(), &["--json", "--actor", "receipt-test", "after-publish", "core", "--move", "peer"]);
            let marker = write_vanish_shim(&mut command, &f.root, f.git.repo(), &target, remove_with_git, at);
            let output = command.output().unwrap();
            assert!(marker.exists(), "shim did not fire");
            assert!(!target.exists(), "target still exists");
            let report = check(output, "after-publish", 0, "after-published");
            assert!(report.strings("moved").contains(&"peer".to_string()));
            let tip = f.git.read_ref("refs/heads/zone/peer").unwrap().unwrap();
            assert_ne!(tip, peer);
        });
        if let Err(error) = result {
            let detail = error.downcast_ref::<String>().map(String::as_str)
                .or_else(|| error.downcast_ref::<&str>().copied()).unwrap_or("non-string panic");
            failures.push(format!("{name}: {detail}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
