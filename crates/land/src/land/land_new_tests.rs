// codechi:test zut
use crate::Land;
use git_memory::GitMemory;
use join_memory::JoinMemory;
use oplog_memory::LogMemory;
use snapshot_memory::SnapshotMemory;
use system_memory::Memory;

#[test]
fn keeps_every_handle_it_was_given() {
    let (git, origin_git) = (GitMemory::new("/repo"), GitMemory::new("/origin"));
    let (log, origin_log) = (LogMemory::new(&git), LogMemory::new(&origin_git));
    let join = JoinMemory::new(&git);
    let snapshot = SnapshotMemory::new();
    let (fs, runner) = (Memory::new(), Memory::new());
    let rows: [(&str, Option<(&GitMemory, &LogMemory<'_, GitMemory>)>); 2] =
        [("an origin", Some((&origin_git, &origin_log))), ("no origin", None)];
    for (name, origin) in rows {
        let land = Land::new(&git, &log, origin, &join, &snapshot, &fs, &runner);
        assert!(std::ptr::eq(land.git, &git), "{name}: git");
        assert!(std::ptr::eq(land.log, &log), "{name}: log");
        match (land.origin, origin) {
            (Some((kept_git, kept_log)), Some((given_git, given_log))) => {
                assert!(std::ptr::eq(kept_git, given_git), "{name}: origin git");
                assert!(std::ptr::eq(kept_log, given_log), "{name}: origin log");
            }
            (None, None) => {}
            _ => panic!("{name}: the origin was not kept"),
        }
        assert!(std::ptr::eq(land.join, &join), "{name}: join");
        assert!(std::ptr::eq(land.snapshot, &snapshot), "{name}: snapshot");
        assert!(std::ptr::addr_eq(land.fs, &fs), "{name}: file system");
        assert!(std::ptr::addr_eq(land.runner, &runner), "{name}: runner");
    }
}
