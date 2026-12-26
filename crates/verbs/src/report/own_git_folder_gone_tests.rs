// codechi:test zut

use std::path::Path;

use wuji_types::GitError;

use super::{own_git_folder_gone, ExitCode, OutValue, Report};

#[test]
fn own_git_folder_gone_answers_only_the_own_folder_missing() {
    let own = Some(Path::new("/w/cli"));
    let gone = || Some(GitError::no_folder(Path::new("/w/cli")));
    let rows = [
        ("no own folder", None, gone(), vec![], None),
        ("no git error", own, None, vec![], None),
        ("another git error", own, Some(GitError::refusal(vec![], "git failed")), vec![], None),
        ("another folder", own, Some(GitError::no_folder(Path::new("/w/other"))), vec![], None),
        ("the own folder", own, gone(), vec![], Some(vec!["no folder at /w/cli; nothing changed"])),
        (
            "the own folder after a move",
            own,
            gone(),
            vec!["a ref moved".to_string()],
            Some(vec!["a ref moved", "no folder at /w/cli; nothing else changed"]),
        ),
    ];
    for (name, own, git, earlier, lines) in rows {
        let expected = lines.map(|lines| Report {
            verb: "save".to_string(),
            exit: ExitCode::Refused,
            outcome: "folder-gone".to_string(),
            lines: lines.into_iter().map(str::to_string).collect(),
            owner: Some("whoever gave the folder".to_string()),
            next: "nothing to do here: there is no folder at /w/cli; ccwuji disk lists the folders that stand"
                .to_string(),
            fields: vec![("folder".to_string(), OutValue::Text("/w/cli".to_string()))],
        });
        assert_eq!(own_git_folder_gone("save", own, git.as_ref(), earlier), expected, "{name}");
    }
}
