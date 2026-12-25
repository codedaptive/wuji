// codechi:test zut
use crate::Join;
use git_memory::GitMemory;
use oplog_memory::LogMemory;
use system_memory::Memory;

#[test]
fn keeps_the_git_and_the_file_system_it_was_given() {
    let git = GitMemory::new("/repo");
    let log = LogMemory::new(&git);
    let fs = Memory::new();
    let join = Join::new(&git, &log, &fs);
    assert!(std::ptr::eq(join.git, &git));
    assert!(std::ptr::eq(join.log, &log));
    assert!(std::ptr::addr_eq(join.fs, &fs));
}
