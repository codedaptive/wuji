// codechi:test zit
use ccvcslib::{ConfigSetting, VcsError, VcsFailure};
use std::path::PathBuf;

use crate::hooks_path_setting_from_vcs::hooks_path_setting_from_vcs;
use crate::{ConfigScope, HooksPathSetting};

/// A row's expected answer: the setting's value, scope and origin, or the error's code and stderr.
type Want = Result<Option<(&'static str, ConfigScope, &'static str)>, (Option<i32>, &'static str)>;

/// What ccvcslib's question 92 answers.
type Answer = Result<Option<ConfigSetting>, VcsError>;

#[test]
fn reads_each_answer() {
    use ccvcslib::ConfigScope as Vcs;
    let setting = |value: &str, scope, origin: &str| -> Answer {
        Ok(Some(ConfigSetting { value: value.to_string(), scope, origin: PathBuf::from(origin) }))
    };
    let bad = "fatal: bad config line 1 in file /r/.git/config\n";
    let rows: [(&str, Answer, Want); 8] = [
        ("unset", Ok(None), Ok(None)),
        ("system", setting("h", Vcs::System, "/etc/gitconfig"), Ok(Some(("h", ConfigScope::System, "/etc/gitconfig")))),
        ("global", setting("h", Vcs::Global, "/u/.gitconfig"), Ok(Some(("h", ConfigScope::Global, "/u/.gitconfig")))),
        ("local", setting("h", Vcs::Local, "/r/.git/config"), Ok(Some(("h", ConfigScope::Local, "/r/.git/config")))),
        (
            "worktree",
            setting("h", Vcs::Worktree, "/r/.git/config.worktree"),
            Ok(Some(("h", ConfigScope::Worktree, "/r/.git/config.worktree"))),
        ),
        ("empty", setting("", Vcs::Local, "/r/.git/config"), Ok(Some(("", ConfigScope::Local, "/r/.git/config")))),
        (
            "line break",
            setting("a\nb", Vcs::Local, "/r/.git/config"),
            Ok(Some(("a\nb", ConfigScope::Local, "/r/.git/config"))),
        ),
        ("failure", Err(VcsError::Failed(VcsFailure::new(bad, Some(3)))), Err((Some(3), bad))),
    ];
    for (name, answer, want) in rows {
        let got = hooks_path_setting_from_vcs(answer).map_err(|e| (e.code, e.stderr));
        let want = want
            .map(|v| {
                v.map(|(value, scope, origin)| HooksPathSetting {
                    value: value.to_string(),
                    scope,
                    origin: PathBuf::from(origin),
                })
            })
            .map_err(|(code, err)| (code, err.to_string()));
        assert_eq!(got, want, "{name}");
    }
}
