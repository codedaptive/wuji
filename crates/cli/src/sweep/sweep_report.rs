//! The report of a `ccwuji sweep` that finished.

use std::path::Path;

use folders::{HeldFolder, HeldReason, SetAsideSwept, SweepBuildOutcome, SweptRefs};

use crate::folder::path_why_value;
use crate::report::{next_word, ExitCode, OutValue, Report};

/// Exit 0. Outcome "swept" when a ref was deleted, a gone folder torn down, a build dir removed or a set-aside
/// folder deleted, naming each, else "nothing-to-sweep" with the line "nothing to sweep". Each unreachable folder
/// `swept` names is a line of its own with its why, and changes no outcome: nothing of it was touched (SPEC-cli 05).
/// Each folder `set_aside` deleted is a line `deleted files set aside at <path>`, each it left a line
/// `left files set aside at <path>: <why>`, after the build dir lines; a left one changes neither outcome nor next.
/// With `build` (--idle-days given), the bytes its build dirs freed; without, a line that the build dirs were not
/// swept. Each gone, joined folder `swept` held is a line `left gone folder <path>: <why>` after the unreachable
/// lines and changes no outcome; its why is folders' own when the last snapshot holds work its branch lacks, else
/// folders' why (gitio's refusal) followed by "; Wuji cannot read that commit, so the folder is kept as it is".
/// Next: with any unreachable folder, "reach the volume each was on, then sweep again"; else, with any folder held
/// for snapshot work, `ccwuji folder remove <path> --drop --actor <name>` for each, joined by "; ", each path going in
/// through report::next_word (one shell word in plain, raw in --json; one held for an unreadable commit gets none:
/// remove reads the same commit and fails on it too); else "nothing to do". The lines show each path raw. Fields:
/// deleted, gone (paths), unreachable (objects of path and why), held (objects of path and the printed why),
/// removed, freed_bytes (null without --idle-days), set_aside (paths), set_aside_left (objects of path and why).
pub fn sweep_report(swept: &SweptRefs, build: Option<&SweepBuildOutcome>, set_aside: &SetAsideSwept) -> Report {
    let removed: Vec<String> =
        build.map_or_else(Vec::new, |b| b.removed.iter().map(|path| path.display().to_string()).collect());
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
    let next = sweep_next(swept);
    Report {
        verb: "sweep".to_string(),
        exit: ExitCode::Done,
        outcome: if did { "swept" } else { "nothing-to-sweep" }.to_string(),
        lines,
        owner: None,
        next,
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
            ("set_aside".to_string(), OutValue::Texts(set_aside_deleted)),
            ("set_aside_left".to_string(), OutValue::List(set_aside_left)),
        ],
    }
}

/// The why printed for a held folder, chosen by folders' HeldFolder::reason: folders' own why for snapshot work, else
/// gitio's refusal with what Wuji does about it.
fn held_why(folder: &HeldFolder) -> String {
    match folder.reason() {
        HeldReason::SnapshotHoldsWork => folder.why.clone(),
        HeldReason::Unreadable(why) => format!("{why}; Wuji cannot read that commit, so the folder is kept as it is"),
    }
}

/// Reaching an unreachable volume comes first; else dropping each folder held for snapshot work, its path a
/// report::next_word; else nothing.
fn sweep_next(swept: &SweptRefs) -> String {
    if !swept.unreachable.is_empty() {
        return "reach the volume each was on, then sweep again".to_string();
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
