// codechi:test rit
use super::fixture::World;
use crate::support::{with_op_log, with_store};
use wuji_api::LogOps;
use std::fs;
use wuji_api::GitRepo;
use wuji_types::{LockName, LockRecord};

#[test]
fn a_live_land_lock_refuses_before_after_publish_and_names_the_exact_holder() {
    let w = World::new(); w.core(&[("src/file", b"published\n")]); w.publish();
    let holder = LockRecord { start: None, pid: std::process::id(), host: oplog_files::host_name().unwrap(), key: "after-publish-held-land".into(), since: 1700000000 };
    let lock = with_store(&w.s.f.common, |store| oplog::acquire_lock_in(store, &LockName::Land, &holder)).unwrap();
    let before = w.store(); let folders = (w.folder_state(&w.s.f.zone), w.folder_state(&w.b));
    let r = w.s.app(&["after-publish", "core", "--move", "b"], 4, "busy");
    assert_eq!(r.number("holder_pid"), u64::from(holder.pid)); assert_eq!(r.text("holder_host"), holder.host);
    assert_eq!(r.text("holder_key"), holder.key); assert_eq!(r.number("since"), holder.since);
    assert_eq!(r.text("owner"), format!("pid {} on {}", holder.pid, holder.host));
    assert_eq!(r.text("next"), "repeat the same command later");
    assert_eq!(w.store(), before); assert_eq!((w.folder_state(&w.s.f.zone), w.folder_state(&w.b)), folders);
    assert!(lock.path.exists()); oplog::release_lock_in(oplog_files::Files::of_lock(&lock.path).store(), &lock).unwrap(); assert!(!lock.path.exists());
    let done = w.after(0, "after-published"); assert_eq!(done.strings("moved"), &["core", "b"]);
}

#[test]
fn held_join_lock_skips_that_zone_but_finishes_the_other() {
    let w = World::new(); w.core(&[("src/file", b"published\n")]); let (_, origin) = w.publish();
    let holder = LockRecord { start: None, pid: std::process::id(), host: oplog_files::host_name().unwrap(), key: "held-join".into(), since: 1700000000 };
    crate::support::join_wait(&w.s.f.common, 0);
    let lock = with_store(&w.s.f.common, |store| oplog::acquire_lock_in(store, &LockName::Join("b".into()), &holder)).unwrap();
    let before_tip = w.tip("b"); let before_folder = w.folder_state(&w.b);
    let output = w.s.command(w.s.f.git.repo(), &["after-publish", "core", "--move", "b"]).output().unwrap();
    let r = crate::json::read(output, "after-publish", 3);
    assert!(r.strings("lines").contains(&format!("zone b not moved: join-b is held by pid {} on {} since {} (unix seconds)", holder.pid, holder.host, holder.since)));
    assert_eq!(r.strings("held"), &["b"]);
    assert!(r.text("next").starts_with("repeat the same command: ccwuji after-publish"));
    assert_eq!(w.tip("b"), before_tip); assert_eq!(w.folder_state(&w.b), before_folder);
    assert_eq!(w.tip("core"), origin); w.folder_at(&w.s.f.zone, &origin, &[("src/file", b"published\n")]);
    oplog::release_lock_in(oplog_files::Files::of_lock(&lock.path).store(), &lock).unwrap();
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

#[test]
fn after_publish_moves_before_short_holders_can_reacquire() {
    use std::io::{BufRead, BufReader};
    use std::time::{Duration, Instant};

    let w = World::new();
    w.core(&[("src/file", b"published\n")]);
    let (_, origin) = w.publish();
    let f = &w.s.f;
    crate::support::join_wait(&f.common, 30);
    let name = LockName::Join("b".into());
    let holder = LockRecord {
        pid: std::process::id(), host: oplog_files::host_name().unwrap(), key: "short-holder".into(),
        since: 1700000000, start: None,
    };
    let first = with_store(&f.common, |store| oplog::acquire_lock_in(store, &name, &holder)).unwrap();
    let mut child = w.s.command(f.git.repo(), &["after-publish", "--move", "b"]).spawn().unwrap();
    let mut notices = BufReader::new(child.stderr.take().unwrap()).lines();
    let notice = notices.next().transpose().unwrap();
    let start = Instant::now();
    oplog::release_lock_in(oplog_files::Files::of_lock(&first.path).store(), &first).unwrap();
    let mut observed = Vec::new();
    for _ in 0..6 {
        with_op_log(&f.git, &f.common, |log| {
            log.with_lock_waiting(&name, "short-holder", Duration::from_secs(30), || {
                observed.push(w.tip("b"));
                std::thread::sleep(Duration::from_millis(5));
                Ok::<_, ()>(())
            })
        }).unwrap();
    }
    let output = child.wait_with_output().unwrap();
    assert_eq!(notice.unwrap(), format!(
        "waiting for join-b held by pid {} on {} for op short-holder since 1700000000 (unix seconds)",
        holder.pid, holder.host
    ));
    assert!(notices.next().is_none());
    let r = crate::json::check(output, "after-publish", 0, "after-published");
    assert_eq!(r.strings("moved"), &["b"]);
    assert!(r.strings("held").is_empty());
    assert_eq!(observed, vec![origin.clone(); 6], "a later holder overtook the waiting child");
    assert!(start.elapsed() < Duration::from_secs(30));
    w.folder_at(&w.b, &origin, &[("src/file", b"published\n")]);
    assert!(!first.path.exists());
}
