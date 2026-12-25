// codechi:test zit
use super::maintenance_support::{worktree, Removal, BRANCH};
use folders::folder_presence;
use system_memory::Method;
use wuji_types::{FolderError, Presence};
use wuji_api::{FileSystem, GitFolder};

#[test]
fn presence_refuses_worktrees_without_a_folder_record() {
    let m = Removal::new();
    m.f.files.remove_file(&m.git_dir.join("wuji-folder.json")).unwrap();
    let entries = m.f.git.worktree_list().unwrap();
    for entry in [entries.iter().find(|w| w.admin_dir.is_none()).unwrap(), entries.iter().find(|w| w.branch.as_deref() == Some(BRANCH)).unwrap()] {
        assert!(matches!(folder_presence(&*m.f.files, entry), Err(FolderError::NotAFolder { path, reason }) if path == entry.path && !reason.is_empty()));
    }
}

#[test]
fn presence_errors_on_a_faulty_record_and_never_takes_a_failed_volume_lookup_as_gone() {
    let m = Removal::new();
    let files = &*m.f.files;
    let record = m.git_dir.join("wuji-folder.json");
    let entry = worktree(m.f.git, BRANCH);
    let denied = || std::io::Error::other("denied");

    files.fail_once(Method::Read, denied());
    let unreadable = folder_presence(files, &entry);
    assert!(matches!(&unreadable, Err(FolderError::Io { path, source }) if path == &record && source.to_string() == "denied"), "{unreadable:?}");

    files.remove_tree(&m.folder).unwrap();
    files.fail_once(Method::VolumeOf, denied());
    let unanswered = folder_presence(files, &entry);
    assert!(matches!(&unanswered, Ok(Presence::Unreachable { why }) if why.contains("denied")), "{unanswered:?}");
    let answered = folder_presence(files, &entry);
    assert!(matches!(&answered, Ok(Presence::Gone { .. })), "{answered:?}");

    files.write_whole(&record, b"{\"kind\":\"request\"}\n").unwrap();
    let malformed = folder_presence(files, &entry);
    assert!(matches!(&malformed, Err(FolderError::Record { path, .. }) if path == &record), "{malformed:?}");
}
