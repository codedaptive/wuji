use land::{pinned_next_lines, AddReleaseAnswer, BranchState, ReleaseOutcome, ReleaseStore, StoreWrite};

use super::{
    line_version_text, pinned_form, policy_refusal_next, release_outcome_from, release_said, store_name,
    store_views_from, CreatedView, ReleaseView, RoleView,
};

pub(crate) fn release_view_from(
    answer: &AddReleaseAnswer,
    actor: &str,
    origin_branch: &str,
    given: &[String],
) -> ReleaseView {
    let plan = answer.plan.as_ref();
    let mut view = ReleaseView {
        actor: actor.to_string(),
        outcome: release_outcome_from(&answer.outcome),
        version: plan.map(|plan| line_version_text(&plan.version)),
        policy_commit: plan.map(|plan| plan.policy_commit.to_string()),
        roles: plan.map_or_else(Vec::new, |plan| {
            plan.branches
                .iter()
                .map(|planned| RoleView {
                    role: planned.role.clone(),
                    name: planned.branch.clone(),
                    start: planned.start.to_string(),
                })
                .collect()
        }),
        stores: store_views_from(&answer.stores, &answer.branches, &answer.outcome),
        created: created(answer),
        line_whole_at_read: answer.line_whole_at_read,
        guarded_on: answer.stores.iter().filter_map(|store| match &store.store {
            ReleaseStore::Remote(remote) if !store.guarded.is_empty() => Some(remote.clone()),
            _ => None,
        }).collect(),
        reason: None,
        other_pushes: Vec::new(),
        said: Vec::new(),
        next: next(answer, actor, origin_branch, given),
        policy_note: answer.notes.first().cloned(),
    };
    answer_words(answer, origin_branch, &mut view);
    view.said.extend(answer.next.iter().flat_map(pinned_next_lines));
    view
}

fn answer_words(answer: &AddReleaseAnswer, origin_branch: &str, view: &mut ReleaseView) {
    let (primary, mut message) = match &answer.outcome {
        ReleaseOutcome::PushFailed { remote, .. } | ReleaseOutcome::PushRefused { remote, .. } => (Some(remote), None),
        _ => (None, release_said(&answer.outcome, origin_branch)),
    };
    for (store, mapped) in answer.stores.iter().zip(&view.stores) {
        let ReleaseStore::Remote(remote) = &store.store else { continue };
        let (outcome, text) = match &store.write {
            StoreWrite::Failed { git_line } if !mapped.reachable => {
                message = None;
                let line = format!(
                    "the push to {remote} failed and {remote} could not be read after it; what {remote} holds is unknown"
                );
                view.other_pushes.push((super::ReleaseOutcome::PushFailed, [line, git_line.clone()]));
                continue;
            }
            StoreWrite::Failed { git_line } => (
                ReleaseOutcome::PushFailed { remote: remote.clone(), git_line: git_line.clone() }, git_line,
            ),
            StoreWrite::Refused { refname, reason } => (
                ReleaseOutcome::PushRefused { remote: remote.clone(), refname: refname.clone(), reason: reason.clone() },
                reason,
            ),
            _ => continue,
        };
        let Some(line) = release_said(&outcome, origin_branch) else { continue };
        if primary == Some(remote) {
            view.said.push(line);
            view.reason = Some(text.clone());
        } else {
            view.other_pushes.push((release_outcome_from(&outcome), [line, text.clone()]));
        }
    }
    view.said.extend(message);
}

fn created(answer: &AddReleaseAnswer) -> Vec<CreatedView> {
    let dry_run = answer.outcome == ReleaseOutcome::DryRun;
    let start = |role: &str| {
        answer
            .plan
            .iter()
            .flat_map(|plan| &plan.branches)
            .find(|planned| planned.role == role)
            .map(|planned| &planned.start)
    };
    answer
        .branches
        .iter()
        .filter_map(|branch| {
            let id = match (dry_run, &branch.state) {
                (true, BranchState::Absent) => start(&branch.role),
                (false, BranchState::Created) => branch.found.as_ref(),
                _ => None,
            }?;
            Some(CreatedView { store: store_name(&branch.store), name: branch.branch.clone(), id: id.to_string() })
        })
        .collect()
}

fn next(answer: &AddReleaseAnswer, actor: &str, origin_branch: &str, given: &[String]) -> Option<String> {
    match &answer.outcome {
        ReleaseOutcome::RefMissing { refname } => {
            return Some(if refname == &format!("refs/heads/{origin_branch}") {
                format!("create {refname} or give --policy-at <commit>, then repeat")
            } else {
                format!("create {refname}, or use --version <X.Y> --from <rev>, then repeat")
            });
        }
        ReleaseOutcome::RemoteUnreachable { .. } if answer.plan.is_none() && answer.next.is_none() => {
            return Some(format!("ccwuji add-release {} --actor {actor}", given.join(" ")));
        }
        ReleaseOutcome::Policy(refusal) => return Some(policy_refusal_next(refusal)),
        ReleaseOutcome::NoTagForVersion { version } => {
            let version = line_version_text(version);
            return Some(format!("ccwuji add-release --version {version} --from <rev> --actor {actor}"));
        }
        ReleaseOutcome::UnknownRevision { .. } => {
            return Some("name a commit this repository holds, then repeat".to_string());
        }
        _ => {}
    }
    if let Some(pinned) = &answer.next {
        let starts = pinned.from.iter().map(|pin| (pin.role.clone(), pin.id.to_string())).collect::<Vec<_>>();
        return Some(pinned_form(&line_version_text(&pinned.version), &starts, pinned.policy_at.as_str(), actor));
    }
    answer.plan.as_ref().map(|plan| {
        let starts =
            plan.branches.iter().map(|planned| (planned.role.clone(), planned.start.to_string())).collect::<Vec<_>>();
        pinned_form(&line_version_text(&plan.version), &starts, plan.policy_commit.as_str(), actor)
    })
}
