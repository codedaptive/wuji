// codechi:test zut

use std::path::Path;

use wuji_types::{GitError, NOT_A_REPOSITORY_STDERR};
use verbs::report::{ExitCode, OutValue};

use super::{common_read_report, entry_only_fs::EntryOnlyFs};
use crate::args::parse_args;

#[test]
fn common_read_report_uses_the_verbs_own_folder() {
    let not_a_repository = || GitError { args: vec![], code: Some(128), stderr: NOT_A_REPOSITORY_STDERR.into() };
    let rows = [
        ("release absent", vec!["folder", "release", "given"], vec![], not_a_repository(), "folder", ExitCode::Usage, "not-a-repository", vec!["git: exit code 128: fatal: not a git repository"], "whoever ran this command", "run it inside a Wuji folder", None),
        ("release standing", vec!["folder", "release", "given"], vec!["/work/given"], not_a_repository(), "folder", ExitCode::Usage, "not-a-repository", vec!["git: exit code 128: fatal: not a git repository"], "whoever ran this command", "run it inside a Wuji folder", None),
        ("widen absent", vec!["folder", "widen", "given", "src"], vec![], not_a_repository(), "folder", ExitCode::Usage, "not-a-repository", vec!["git: exit code 128: fatal: not a git repository"], "whoever ran this command", "run it inside a Wuji folder", None),
        ("narrow absent", vec!["folder", "narrow", "given"], vec![], not_a_repository(), "folder", ExitCode::Usage, "not-a-repository", vec!["git: exit code 128: fatal: not a git repository"], "whoever ran this command", "run it inside a Wuji folder", None),
        ("refresh absent", vec!["folder", "refresh", "given"], vec![], not_a_repository(), "folder", ExitCode::Usage, "not-a-repository", vec!["/work is in no git repository", "git: exit code 128: fatal: not a git repository"], "whoever sets up Wuji in this repository", "run ccwuji folder inside the git repository", None),
        ("remove absent", vec!["folder", "remove", "given"], vec![], not_a_repository(), "folder", ExitCode::Usage, "not-a-repository", vec!["/work is in no git repository", "git: exit code 128: fatal: not a git repository"], "whoever sets up Wuji in this repository", "run ccwuji folder inside the git repository", None),
        ("release given no folder", vec!["folder", "release", "given"], vec!["/work/given"], GitError::no_folder(Path::new("/work/given")), "folder", ExitCode::Refused, "folder-gone", vec!["no folder at /work/given; nothing changed"], "whoever gave the folder", "nothing to do here: there is no folder at /work/given; ccwuji disk lists the folders that stand", Some("/work/given")),
        ("widen given no folder", vec!["folder", "widen", "given", "src"], vec!["/work/given"], GitError::no_folder(Path::new("/work/given")), "folder", ExitCode::Refused, "folder-gone", vec!["no folder at /work/given; nothing changed"], "whoever gave the folder", "nothing to do here: there is no folder at /work/given; ccwuji disk lists the folders that stand", Some("/work/given")),
        ("narrow given no folder", vec!["folder", "narrow", "given"], vec!["/work/given"], GitError::no_folder(Path::new("/work/given")), "folder", ExitCode::Refused, "folder-gone", vec!["no folder at /work/given; nothing changed"], "whoever gave the folder", "nothing to do here: there is no folder at /work/given; ccwuji disk lists the folders that stand", Some("/work/given")),
        ("refresh given no folder", vec!["folder", "refresh", "given"], vec!["/work/given"], GitError::no_folder(Path::new("/work/given")), "folder", ExitCode::Refused, "folder-gone", vec!["no folder at /work/given; nothing changed"], "whoever gave the folder", "nothing to do here: there is no folder at /work/given; ccwuji disk lists the folders that stand", Some("/work/given")),
        ("remove given no folder", vec!["folder", "remove", "given"], vec!["/work/given"], GitError::no_folder(Path::new("/work/given")), "folder", ExitCode::Refused, "folder-gone", vec!["no folder at /work/given; nothing changed"], "whoever gave the folder", "nothing to do here: there is no folder at /work/given; ccwuji disk lists the folders that stand", Some("/work/given")),
        ("release working folder gone", vec!["folder", "release", "given"], vec!["/work/given"], GitError::no_folder(Path::new("/work")), "folder", ExitCode::Failure, "failed", vec!["git: no exit code: no folder at /work"], "", "repeat the same command", None),
        ("zone", vec!["folder", "zone", "z", "given"], vec![], not_a_repository(), "folder", ExitCode::Usage, "not-a-repository", vec!["/work is in no git repository", "git: exit code 128: fatal: not a git repository"], "whoever sets up Wuji in this repository", "run ccwuji folder inside the git repository", None),
        ("keep absent", vec!["folder", "keep", "1"], vec![], not_a_repository(), "folder", ExitCode::Refused, "folder-gone", vec!["no folder at /work; nothing changed"], "whoever gave the folder", "nothing to do here: there is no folder at /work; ccwuji disk lists the folders that stand", Some("/work")),
        ("keep standing", vec!["folder", "keep", "1"], vec!["/work"], not_a_repository(), "folder", ExitCode::Usage, "not-a-repository", vec!["git: exit code 128: fatal: not a git repository"], "whoever ran this command", "run it inside a Wuji folder", None),
        ("snapshot absent", vec!["snapshot"], vec![], not_a_repository(), "snapshot", ExitCode::Refused, "folder-gone", vec!["no folder at /work; nothing changed"], "whoever gave the folder", "nothing to do here: there is no folder at /work; ccwuji disk lists the folders that stand", Some("/work")),
        ("other config verb", vec!["disk"], vec![], not_a_repository(), "disk", ExitCode::Usage, "not-a-repository", vec!["/work is in no git repository", "git: exit code 128: fatal: not a git repository"], "whoever sets up Wuji in this repository", "run ccwuji disk inside the git repository", None),
    ];
    for (name, words, standing, error, verb, exit, outcome, lines, owner, next, folder) in rows {
        let argv = words.into_iter().chain(["--actor", "a"]).map(str::to_string).collect::<Vec<_>>();
        let args = parse_args(&argv).unwrap();
        let fs = EntryOnlyFs { standing: standing.into_iter().map(Into::into).collect() };
        let report = common_read_report(&args, Path::new("/work"), error, &fs);
        assert_eq!(report.verb, verb, "{name}");
        assert_eq!(report.exit, exit, "{name}");
        assert_eq!(report.outcome, outcome, "{name}");
        assert_eq!(report.lines, lines, "{name}");
        assert_eq!(report.owner.as_deref(), (!owner.is_empty()).then_some(owner), "{name}");
        assert_eq!(report.next, next, "{name}");
        assert_eq!(report.fields, folder.map(|f| vec![("folder".into(), OutValue::Text(f.into()))]).unwrap_or_default(), "{name}");
    }
}
