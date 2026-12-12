use super::{set_aside_line, UninitRemoval};
use crate::report::{ExitCode, OutValue, Report};

pub fn uninit_removed_report(removal: &UninitRemoval) -> Report {
    let mut lines = vec![format!(
        "removed the guard's {} hooks, {} folders, {} branches and {} hidden refs, and Wuji's state",
        removal.hooks.len(), removal.folders.len(), removal.branches.len(), removal.refs.len()
    )];
    lines.extend(removal.guard_line.iter().cloned());
    lines.extend(removal.set_aside_left.iter().map(set_aside_line));
    if removal.worktree_config {
        lines.push(
            "git set extensions.worktreeConfig for Wuji's sparse folders; it stays, since Wuji cannot tell \
             whether it was set before: git config --unset extensions.worktreeConfig removes it".into(),
        );
    }
    lines.push(format!(
        "the remote {remote} keeps what Wuji pushed: list it with git ls-remote {remote} 'refs/wuji/*' \
         'refs/wuji-backup/*' and delete each with git push {remote} --delete <ref>",
        remote = removal.remote
    ));
    lines.push(
        "the machine keeps what is not this repository's: the folder ccvcslib-git-slots-<user id> in the \
         system's temporary folder, and ~/.local/state/ccwuji".into(),
    );
    let removed = OutValue::Object(vec![
        ("hooks".into(), sorted(removal.hooks.clone())),
        ("folders".into(), sorted(removal.folders.iter().map(|p| p.display().to_string()).collect())),
        ("branches".into(), sorted(removal.branches.clone())),
        ("refs".into(), sorted(removal.refs.clone())),
    ]);
    Report {
        verb: "uninit".into(),
        exit: ExitCode::Done,
        outcome: "removed".into(),
        owner: None,
        next: "to take ccwuji off this machine as well, remove it the way you installed it".into(),
        fields: vec![("removed".into(), removed), ("left".into(), OutValue::Texts(lines[1..].to_vec()))],
        lines,
    }
}

fn sorted(mut names: Vec<String>) -> OutValue {
    names.sort();
    OutValue::Texts(names)
}
