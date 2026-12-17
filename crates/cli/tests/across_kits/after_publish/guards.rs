// codechi:test rit
//! CLI run_after_publish/locked_act joined to actual Oplog Land locking and shell config loading.
use super::fixture::World;
use oplog::{KillPidProbe, LockName, LockRecord};
use std::fs;

#[test]
fn a_live_land_lock_refuses_before_after_publish_and_names_the_exact_holder() {
    let w = World::new(); w.core(&[("src/file", b"published\n")]); w.publish();
    let holder = LockRecord { pid: std::process::id(), host: oplog::host_name().unwrap(), key: "after-publish-held-land".into(), since: 1700000000 };
    let lock = oplog::acquire_lock(&w.s.f.common, &LockName::Land, &holder, &KillPidProbe).unwrap();
    let before = w.store(); let folders = (w.folder_state(&w.s.f.zone), w.folder_state(&w.b));
    let r = w.s.app(&["after-publish", "core", "--move", "b"], 4, "busy");
    assert_eq!(r.number("holder_pid"), u64::from(holder.pid)); assert_eq!(r.text("holder_host"), holder.host);
    assert_eq!(r.text("holder_key"), holder.key); assert_eq!(r.number("since"), holder.since);
    assert_eq!(r.text("owner"), format!("pid {} on {}", holder.pid, holder.host));
    assert_eq!(r.text("next"), "repeat the same command later");
    assert_eq!(w.store(), before); assert_eq!((w.folder_state(&w.s.f.zone), w.folder_state(&w.b)), folders);
    assert!(lock.path.exists()); oplog::release_lock(&lock).unwrap(); assert!(!lock.path.exists());
    let done = w.after(0, "after-published"); assert_eq!(done.strings("moved"), &["core", "b"]);
}

#[test]
fn held_join_lock_skips_that_zone_but_finishes_the_other() {
    let w = World::new(); w.core(&[("src/file", b"published\n")]); let (_, origin) = w.publish();
    let holder = LockRecord { pid: std::process::id(), host: oplog::host_name().unwrap(), key: "held-join".into(), since: 1700000000 };
    let lock = oplog::acquire_lock(&w.s.f.common, &LockName::Join("b".into()), &holder, &KillPidProbe).unwrap();
    let before_tip = w.tip("b"); let before_folder = w.folder_state(&w.b);
    let output = w.s.command(&w.s.f.git.repo, &["after-publish", "core", "--move", "b"]).output().unwrap();
    let r = crate::json::read(output, "after-publish", 3);
    assert!(r.strings("lines").contains(&format!("zone b not moved: join-b is held by pid {} on {} since {} (unix seconds)", holder.pid, holder.host, holder.since)));
    assert_eq!(r.strings("held"), &["b"]);
    assert!(r.text("next").starts_with("repeat the same command: ccwuji after-publish"));
    assert_eq!(w.tip("b"), before_tip); assert_eq!(w.folder_state(&w.b), before_folder);
    assert_eq!(w.tip("core"), origin); w.folder_at(&w.s.f.zone, &origin, &[("src/file", b"published\n")]);
    oplog::release_lock(&lock).unwrap();
}

#[test]
fn missing_config_stops_without_any_work_and_names_init_as_next() {
    let w = World::new(); w.core(&[("src/file", b"published\n")]); w.publish();
    let config = w.s.f.common.join("wuji").join("config.json"); fs::rename(&config, config.with_extension("held")).unwrap();
    let before = w.store(); let folders = (w.folder_state(&w.s.f.zone), w.folder_state(&w.b));
    let r = w.after(2, "no-config");
    assert_eq!(r.strings("lines"), &[format!("there is no Wuji config at {}", config.display()), "nothing ran".into()]);
    assert_eq!(r.text("next"), "ccwuji init"); assert_eq!(w.store(), before);
    assert_eq!((w.folder_state(&w.s.f.zone), w.folder_state(&w.b)), folders);
}
