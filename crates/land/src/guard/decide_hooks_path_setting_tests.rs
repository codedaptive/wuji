// codechi:test rit
//! decide_hooks_path_setting: unset passes; an absolute, `~` or `%(prefix)/` value passes in `local` and `worktree`
//! and is Shared in `system` and `global`; a relative or empty value is Relative in every scope.

use std::path::PathBuf;

use gitio::{ConfigScope, HooksPathSetting};

use super::decide_hooks_path_setting::decide_hooks_path_setting;
use super::hooks_path_verdict::HooksPathVerdict;

fn setting(value: &str, scope: ConfigScope) -> HooksPathSetting {
    HooksPathSetting { value: value.to_string(), scope, origin: PathBuf::from("/etc/gitconfig") }
}

/// Each setting and the verdict decide_hooks_path_setting must answer for it.
#[test]
fn decides_by_form_then_by_scope() {
    use ConfigScope::{Global, Local, System, Worktree};
    use HooksPathVerdict::{Passes, Relative, Shared};
    let rows: Vec<(Option<HooksPathSetting>, HooksPathVerdict)> = vec![
        (None, Passes),
        (Some(setting("/abs/hooks", Local)), Passes),
        (Some(setting("/abs/hooks", Worktree)), Passes),
        (Some(setting("/abs/hooks", System)), Shared(setting("/abs/hooks", System))),
        (Some(setting("/abs/hooks", Global)), Shared(setting("/abs/hooks", Global))),
        (Some(setting("~/hooks", Local)), Passes),
        (Some(setting("~/hooks", Worktree)), Passes),
        (Some(setting("~/hooks", System)), Shared(setting("~/hooks", System))),
        (Some(setting("~/hooks", Global)), Shared(setting("~/hooks", Global))),
        (Some(setting("%(prefix)/hooks", Local)), Passes),
        (Some(setting("%(prefix)/hooks", Worktree)), Passes),
        (Some(setting("%(prefix)/hooks", System)), Shared(setting("%(prefix)/hooks", System))),
        (Some(setting("%(prefix)/hooks", Global)), Shared(setting("%(prefix)/hooks", Global))),
        (Some(setting("hooks", Local)), Relative(PathBuf::from("hooks"))),
        (Some(setting("hooks", Worktree)), Relative(PathBuf::from("hooks"))),
        (Some(setting("hooks", System)), Relative(PathBuf::from("hooks"))),
        (Some(setting("hooks", Global)), Relative(PathBuf::from("hooks"))),
        (Some(setting("", Local)), Relative(PathBuf::from(""))),
        (Some(setting("", Worktree)), Relative(PathBuf::from(""))),
        (Some(setting("", System)), Relative(PathBuf::from(""))),
        (Some(setting("", Global)), Relative(PathBuf::from(""))),
    ];
    let wrong: Vec<String> = rows
        .into_iter()
        .filter_map(|(input, expected)| {
            let label = format!("{input:?}");
            let got = decide_hooks_path_setting(input);
            (got != expected).then(|| format!("{label}: expected {expected:?}, got {got:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "rows answered wrong:\n{}", wrong.join("\n"));
}
