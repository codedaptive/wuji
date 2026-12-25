// codechi:test zit
use super::{paths, support::*};
use join::JoinAnswer;
use wuji_types::Receipts;
use oplog_memory::LogMemory;
use std::path::Path;
use wuji_api::{FileSystem, GitRefs};

macro_rules! resolve_cases {
    ($( $name:ident: $matches:expr ),+ $(,)?) => {$ (
        #[test]
        fn $name() {
            let f = Fixture::new();
            let log = LogMemory::new(&f.git);
            let base = f.commit(&[(RECEIPT, b"base\n"), ("conflict", b"base\n")], None, "base\n");
            let zone = f.commit(&[(RECEIPT, b"zone\n"), ("conflict", b"zone\n")], Some(&base), "zone\n");
            let first = f.commit(&[(RECEIPT, b"base\n"), ("conflict", b"request\n")], Some(&base), "first\n");
            let tip = f.commit(&[(RECEIPT, b"request\n"), ("conflict", b"request\n")], Some(&first), "second\n");
            f.update(ZONE_REF, &zone);
            f.update(FIRST_REF, &tip);
            let paused = f.join(&log, FIRST_REF, &Receipts(&|_: &Path| false)).answer;
            assert!(matches!(paused, JoinAnswer::Conflicted { files, .. } if files == paths(&["conflict"])));
            let tree = f.tree(&[(RECEIPT, b"base\n"), ("conflict", b"resolved\n")]);
            let first_matcher = |path: &Path| !$matches && receipt(path);
            let first_run = f.resolve(&log, &tree, &Receipts(&first_matcher));
            assert!(matches!(first_run.answer.0, JoinAnswer::FilesWritten { files, .. } if files == paths(&["conflict"])));
            f.files.write_whole(&top().join("conflict"), b"resolved\n").unwrap();
            let matcher = |path: &Path| $matches && receipt(path);
            let result = f.resolve(&log, &tree, &Receipts(&matcher));
            if $matches {
                assert_eq!(result.settled, paths(&[RECEIPT]));
                let JoinAnswer::Rebased { to, .. } = result.answer.0 else { panic!("expected rebase") };
                assert_eq!(f.git.read_ref(FIRST_REF).unwrap(), Some(to.clone()));
                assert_eq!(f.contents(&to, RECEIPT), b"zone\n");
            } else {
                assert!(result.settled.is_empty());
                assert!(matches!(result.answer.0, JoinAnswer::Conflicted { commit, files, .. } if commit == tip && files == paths(&[RECEIPT])));
            }
        }
    )+};
}

resolve_cases! {
    resolve_on_base_settling_uses_current_matcher: true,
    resolve_on_base_settling_without_matcher_conflicts: false,
}