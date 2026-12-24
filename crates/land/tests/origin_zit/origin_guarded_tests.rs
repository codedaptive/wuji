// codechi:test zit
use git_memory::GitMemory;
use land::origin_guarded;
use std::io;
use std::path::Path;
use system_memory::{Memory, Method};
use wuji_api::FileSystem;
use wuji_types::GitError;

#[test]
fn origin_guarded_rows() {
    for (case, guard_json, common_dir_fails, entry_fails, expected) in [
        ("guard.json present", true, false, false, true),
        ("guard.json absent", false, false, false, false),
        ("common dir unreadable", true, true, false, false),
        ("entry unreadable", true, false, true, false),
    ] {
        let origin = GitMemory::new("/origin");
        let fs = Memory::new();
        if guard_json {
            fs.write_whole(Path::new("/origin/.git/wuji/guard.json"), b"{}").unwrap();
        }
        if common_dir_fails {
            origin.fail_once("common_dir", GitError { args: vec![], code: Some(128), stderr: "not a git repository".into() });
        }
        if entry_fails {
            fs.fail_once(Method::Entry, io::Error::new(io::ErrorKind::PermissionDenied, "denied"));
        }
        assert_eq!(origin_guarded(&origin, &fs), expected, "{case}");
    }
}
