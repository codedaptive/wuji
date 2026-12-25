use wuji_types::FolderLeft;

use super::{unreachable_folder, BranchFact, UninitFacts, UninitFinding};

pub fn uninit_findings(facts: &UninitFacts) -> Vec<UninitFinding> {
    let mut findings = Vec::new();
    for folder in &facts.unsaved {
        let name = folder.path.display().to_string();
        findings.push(UninitFinding {
            check: 1,
            line: format!("{name} has work that is not saved"),
            next: if folder.zone {
                format!("git -C {name} stash push --include-untracked")
            } else {
                format!("cd {name}, then ccwuji save")
            },
            name,
        });
    }
    for left in &facts.folders_left {
        findings.push(match left {
            FolderLeft::Unreachable { path, why } => unreachable_folder(path, why),
            FolderLeft::GoneSnapshot { path, snapshot_ref, .. } => UninitFinding {
                check: 1,
                name: path.display().to_string(),
                line: format!(
                    "{} is gone, and its last snapshot {snapshot_ref} holds work its branch does not",
                    path.display()
                ),
                next: keep(snapshot_ref),
            },
        });
    }
    for (check, branches, reason) in [
        (2, &facts.requests, "has work its zone does not hold"),
        (3, &facts.attempts, "has work its request does not hold"),
        (4, &facts.zones, "has joined work that origin does not hold"),
        (5, &facts.dropped, "keeps a dropped request's work"),
        (5, &facts.kept_checkouts, "keeps a removed checkout's work"),
    ] {
        for branch in branches.iter().filter(|b| !b.kept && !b.held) {
            findings.push(UninitFinding {
                check,
                name: branch.name.clone(),
                line: format!("{} {reason}", branch.name),
                next: branch_next(check, branch),
            });
        }
    }
    findings.extend(facts.unfinished.iter().map(|item| UninitFinding {
        check: 6,
        name: item.line.clone(),
        line: item.line.clone(),
        next: item.next.clone(),
    }));
    findings.sort_by(|a, b| (a.check, &a.name).cmp(&(b.check, &b.name)));
    findings.dedup();
    findings
}

fn keep(name: &str) -> String {
    format!("git branch <a name of yours> {name}")
}

fn branch_next(check: u8, branch: &BranchFact) -> String {
    let name = &branch.name;
    match (check, &branch.folder) {
        (2, Some(path)) => format!("cd {}, then ccwuji join", path.display()),
        (3, Some(path)) => format!(
            "cd {}, then ccwuji folder keep {} or ccwuji folder drop",
            path.display(), name.rsplit('/').next().unwrap_or_default()
        ),
        (4, _) => format!("squash, land and publish it, or {}", keep(name)),
        (5, _) => format!("{}, or ccwuji sweep --ref {name} once you no longer want it", keep(name)),
        _ => keep(name),
    }
}
