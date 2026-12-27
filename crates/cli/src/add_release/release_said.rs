use land::{PolicyRefusal, ReleaseOutcome};

use super::{
    bad_release_policy_line, line_version_text, names_no_commit_line, no_release_policy_line, remote_unreachable_line,
    store_name,
};

pub(crate) fn release_said(outcome: &ReleaseOutcome, origin_branch: &str) -> Option<String> {
    Some(match outcome {
        ReleaseOutcome::Opened | ReleaseOutcome::AlreadyOpen | ReleaseOutcome::DryRun => return None,
        ReleaseOutcome::RefMissing { refname } if refname.strip_prefix("refs/heads/") == Some(origin_branch) => {
            format!("{refname} does not exist; nothing was read or written")
        }
        ReleaseOutcome::RefMissing { refname } => {
            format!("{refname} does not exist; no line branch was read and nothing was written")
        }
        ReleaseOutcome::Policy(PolicyRefusal::NoPolicy { branch, commit }) => {
            no_release_policy_line(branch, commit.as_str())
        }
        ReleaseOutcome::Policy(PolicyRefusal::BadPolicy { key, rule }) => bad_release_policy_line(key, rule),
        ReleaseOutcome::NoVersion { looked_for, base, base_id } => {
            format!("no current version: looked for {looked_for} at {base} ({base_id})")
        }
        ReleaseOutcome::NoTagForVersion { version } => {
            let version = line_version_text(version);
            format!("no v{version}.* tag and no branch of the {version} line in any store")
        }
        ReleaseOutcome::UnknownRole { role } => format!("the policy names no role {role}"),
        ReleaseOutcome::UnknownRevision { rev } => names_no_commit_line(rev),
        ReleaseOutcome::PinConflict { branch, pinned, found } => {
            format!("{branch} on the line record is at {found}, which does not contain the pinned {pinned}")
        }
        ReleaseOutcome::CopyConflict { store, branch, planned, found } => format!(
            "{branch} in {} is at {found}, which diverges from the planned {planned}",
            store_name(store)
        ),
        ReleaseOutcome::LinePartlyOpen => "the line is partly open".to_string(),
        ReleaseOutcome::KeptChanging { branches } => format!("{} kept changing for three rounds", branches.join(", ")),
        ReleaseOutcome::PolicyChanged { planned_commit, planned_remotes, commit, remotes } => format!(
            "this version's unfinished plan used the policy at {planned_commit} with remotes {}; the policy is now \
             {commit} with remotes {}",
            planned_remotes.join(", "),
            remotes.join(", ")
        ),
        ReleaseOutcome::PushRefused { remote, refname, .. } => format!("{remote} refused {refname}"),
        ReleaseOutcome::RemoteUnreachable { remote } => remote_unreachable_line(remote),
        ReleaseOutcome::PushFailed { remote, .. } => {
            format!("the push to {remote} failed; what {remote} holds now is listed above")
        }
    })
}
