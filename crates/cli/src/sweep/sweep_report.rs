use std::path::{Path, PathBuf};

use wuji_types::{HeldFolder, HeldReason, SetAsideSwept, SweepBuildOutcome, SweptRefs};

use verbs::report::{next_word, path_why_value, ExitCode, OutValue, Report};

pub fn sweep_report(swept: &SweptRefs, build: Option<&SweepBuildOutcome>, set_aside: &SetAsideSwept) -> Report {
    let removed: Vec<String> =
        build.map_or_else(Vec::new, |b| b.removed.iter().map(|path| path.display().to_string()).collect());
    let unreadable = build.map(|b| b.unreadable.as_slice()).unwrap_or_default();
    let gone: Vec<String> = swept.gone.iter().map(|path| path.display().to_string()).collect();
    let set_aside_deleted: Vec<String> = set_aside.deleted.iter().map(|path| path.display().to_string()).collect();
    let did = !swept.deleted.is_empty() || !gone.is_empty() || !removed.is_empty() || !set_aside_deleted.is_empty();
    let mut lines: Vec<String> = swept.deleted.iter().map(|refname| format!("deleted {refname}")).collect();
    lines.extend(gone.iter().map(|path| format!("tore down gone folder {path}")));
    lines.extend(
        swept
            .unreachable
            .iter()
            .map(|folder| format!("left unreachable folder {}: {}", folder.path.display(), folder.why)),
    );
    let held: Vec<(&Path, String)> =
        swept.held.iter().map(|folder| (folder.path.as_path(), held_why(folder))).collect();
    lines.extend(held.iter().map(|(path, why)| format!("left gone folder {}: {why}", path.display())));
    lines.extend(removed.iter().map(|path| format!("removed build dir {path}")));
    lines.extend(unreadable.iter().map(|(path, why)| format!("left unreadable folder {}: {why}", path.display())));
    lines.extend(set_aside_deleted.iter().map(|path| format!("deleted files set aside at {path}")));
    lines.extend(
        set_aside.left.iter().map(|left| format!("left files set aside at {}: {}", left.path.display(), left.why)),
    );
    if !did {
        lines.push("nothing to sweep".to_string());
    }
    lines.push(match build {
        Some(b) => format!("freed {} bytes of build dirs", b.freed_bytes),
        None => "build dirs not swept: no --idle-days".to_string(),
    });
    let unreachable = swept.unreachable.iter().map(|folder| path_why_value(&folder.path, &folder.why)).collect();
    let set_aside_left = set_aside.left.iter().map(|left| path_why_value(&left.path, &left.why)).collect();
    Report {
        verb: "sweep".to_string(),
        exit: ExitCode::Done,
        outcome: if did { "swept" } else { "nothing-to-sweep" }.to_string(),
        lines,
        owner: None,
        next: sweep_next(swept, unreadable),
        fields: vec![
            ("deleted".to_string(), OutValue::Texts(swept.deleted.clone())),
            ("gone".to_string(), OutValue::Texts(gone)),
            ("unreachable".to_string(), OutValue::List(unreachable)),
            (
                "held".to_string(),
                OutValue::List(held.iter().map(|(path, why)| path_why_value(path, why)).collect()),
            ),
            ("removed".to_string(), OutValue::Texts(removed)),
            ("freed_bytes".to_string(), build.map_or(OutValue::Null, |b| OutValue::Number(b.freed_bytes))),
            (
                "unreadable".to_string(),
                OutValue::List(unreadable.iter().map(|(path, why)| path_why_value(path, why)).collect()),
            ),
            ("set_aside".to_string(), OutValue::Texts(set_aside_deleted)),
            ("set_aside_left".to_string(), OutValue::List(set_aside_left)),
        ],
    }
}

fn held_why(folder: &HeldFolder) -> String {
    match folder.reason() {
        HeldReason::SnapshotHoldsWork => folder.why.clone(),
        HeldReason::Unreadable(why) => format!("{why}; Wuji cannot read that commit, so the folder is kept as it is"),
    }
}

fn sweep_next(swept: &SweptRefs, unreadable: &[(PathBuf, String)]) -> String {
    match (swept.unreachable.is_empty(), unreadable.is_empty()) {
        (false, false) => {
            return "reach the volume each unreachable folder was on and make each unreadable one readable by this \
                    user, then sweep again"
                .to_string()
        }
        (false, true) => return "reach the volume each was on, then sweep again".to_string(),
        (true, false) => return "make each readable by this user, then sweep again".to_string(),
        (true, true) => {}
    }
    let drops: Vec<String> = swept
        .held
        .iter()
        .filter(|folder| matches!(folder.reason(), HeldReason::SnapshotHoldsWork))
        .map(|folder| {
            format!("ccwuji folder remove {} --drop --actor <name>", next_word(&folder.path.display().to_string()))
        })
        .collect();
    if drops.is_empty() {
        "nothing to do".to_string()
    } else {
        drops.join("; ")
    }
}
