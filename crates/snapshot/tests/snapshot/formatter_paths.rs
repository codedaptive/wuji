// codechi:test rit
use crate::support::{argv, assert_snapshot_written, blob, formatter, read_file, remove, tree_names, write, Fixture};
use snapshot::{snapshot_folder_formatted, FormatterResult, RefusedFile};
use std::{path::PathBuf, time::Duration};
use system_memory::RunCall;
use wuji_api::GitFolder;
use wuji_types::ChildExit;

#[test]
fn formatter_gets_only_regular_saved_changes_not_deleted_refused_excluded_or_replaced_by_folder_paths() {
    let f = Fixture::new(&[("deleted.txt", b"delete me\n"), ("was-file", b"a file that becomes a folder\n")]);
    write(&f, "root.txt", b"tracked edit\n");
    write(&f, "eligible new.txt", b"new\n");
    remove(&f, "deleted.txt");
    remove(&f, "was-file");
    write(&f, "was-file/child", b"kid\n");
    write(&f, "target/output", b"build\n");
    write(&f, "private/secret", b"secret\n");
    write(&f, "refused.bin", b"123456789");
    let index_before = f.git.index_tree(&f.top).unwrap();
    let run = formatter(&f, ChildExit::Exited { code: Some(0), stderr: vec![] });
    let files = &*f.files;
    let saved = snapshot_folder_formatted(f.git, &f.log, files, files, &f.target, &["private".into()], 8, Some(&run)).unwrap();
    assert_snapshot_written(&f, &saved, &f.head);
    let formatted = saved.formatted.as_ref().unwrap();
    assert_eq!(formatted.result, FormatterResult::Formatted);
    assert_eq!(
        formatted.paths,
        vec![PathBuf::from("root.txt"), PathBuf::from("eligible new.txt"), PathBuf::from("was-file/child")]
    );
    assert_eq!(files.calls(), vec![RunCall {
        program: PathBuf::from("/wuji-fixture/bin/format"),
        argv: argv(&["literal $(touch unexpected)", "--", "root.txt", "eligible new.txt", "was-file/child"]),
        folder: f.top.clone(),
        limit: Duration::from_secs(60),
    }]);
    assert_eq!(tree_names(&f, &saved.tree), ["eligible new.txt", "root.txt", "was-file/child"]);
    assert_eq!(blob(&f, &saved.tree, "root.txt"), b"tracked edit\n");
    assert_eq!(blob(&f, &saved.tree, "eligible new.txt"), b"new\n");
    assert_eq!(blob(&f, &saved.tree, "was-file/child"), b"kid\n");
    assert_eq!(read_file(&f, "target/output"), Some(b"build\n".to_vec()));
    assert_eq!(read_file(&f, "private/secret"), Some(b"secret\n".to_vec()));
    assert_eq!(read_file(&f, "refused.bin"), Some(b"123456789".to_vec()));
    assert_eq!(read_file(&f, "deleted.txt"), None);
    assert_eq!(saved.refused, vec![RefusedFile { path: PathBuf::from("refused.bin"), size: 9, cap: 8 }]);
    assert_eq!(f.git.index_tree(&f.top).unwrap(), index_before);
}
