// codechi:test zut
//! common_dir_from: a `.git` directory or `gitdir:` file names the git dir; its `commondir`, when present, the
//! common dir.

use std::io;
use std::path::PathBuf;

use super::common_dir_from;

/// Name, the folder holding `.git`, the `.git` file's text (None: a directory), the commondir answer ("ERR": a read
/// error), the git dir the commondir read is asked for (None: not asked), the answer.
type Row = (&'static str, &'static str, Option<&'static str>, Option<&'static str>, Option<&'static str>, Option<&'static str>);

#[test]
fn common_dir_from_entry_and_commondir() {
    let rows: [Row; 9] = [
        ("main worktree", "/r", None, None, Some("/r/.git"), Some("/r/.git")),
        ("directory with commondir", "/r", None, Some("../../.."), Some("/r/.git"), Some("/r/.git/../../..")),
        ("linked, relative", "/w", Some("gitdir: ../r/.git/worktrees/w\n"), Some("../..\n"), Some("/w/../r/.git/worktrees/w"), Some("/w/../r/.git/worktrees/w/../..")),
        ("linked, absolute", "/w", Some("gitdir: /r/.git/worktrees/w\r\n"), Some("/r/.git\n"), Some("/r/.git/worktrees/w"), Some("/r/.git")),
        ("gitdir file, no commondir", "/w", Some("gitdir: /r/.git/modules/s"), None, Some("/r/.git/modules/s"), Some("/r/.git/modules/s")),
        ("file not a gitdir line", "/w", Some("gitdir:/r/.git\n"), None, None, None),
        ("empty gitdir", "/w", Some("gitdir: \n"), None, None, None),
        ("empty commondir", "/r", None, Some("\n"), Some("/r/.git"), None),
        ("commondir read error", "/r", None, Some("ERR"), Some("/r/.git"), None),
    ];
    for (name, top, dot_git, commondir, asked, expected) in rows {
        let mut asked_for = None;
        let got = common_dir_from(top.as_ref(), dot_git, |git_dir| {
            asked_for = Some(git_dir.to_path_buf());
            match commondir {
                Some("ERR") => Err(io::Error::other("unreadable")),
                text => Ok(text.map(str::to_string)),
            }
        });
        assert_eq!(got, expected.map(PathBuf::from), "{name}");
        assert_eq!(asked_for, asked.map(PathBuf::from), "{name}: the git dir commondir is read in");
    }
}
