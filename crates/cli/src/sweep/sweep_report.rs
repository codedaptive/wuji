//! The report of a `ccwuji sweep` that finished.

use folders::{SweepBuildOutcome, SweptRefs};

use crate::report::{ExitCode, OutValue, Report};

/// Exit 0. Outcome "swept" when a ref was deleted, a gone folder torn down or a build dir removed, naming each, else
/// "nothing-to-sweep" with the line "nothing to sweep". Each unreachable folder `swept` names is a line of its own
/// with its why, and changes no outcome: nothing of it was touched (SPEC-cli 05). With `build` (--idle-days given),
/// the bytes its build dirs freed; without, a line that the build dirs were not swept. Next: with any unreachable
/// folder, "reach the volume each was on, then sweep again"; else "nothing to do". Fields: deleted, gone (paths),
/// unreachable (objects of path and why), removed, freed_bytes (null without --idle-days).
pub fn sweep_report(swept: &SweptRefs, build: Option<&SweepBuildOutcome>) -> Report {
    let removed: Vec<String> =
        build.map_or_else(Vec::new, |b| b.removed.iter().map(|path| path.display().to_string()).collect());
    let gone: Vec<String> = swept.gone.iter().map(|path| path.display().to_string()).collect();
    let did = !swept.deleted.is_empty() || !gone.is_empty() || !removed.is_empty();
    let mut lines: Vec<String> = swept.deleted.iter().map(|refname| format!("deleted {refname}")).collect();
    lines.extend(gone.iter().map(|path| format!("tore down gone folder {path}")));
    lines.extend(
        swept
            .unreachable
            .iter()
            .map(|folder| format!("left unreachable folder {}: {}", folder.path.display(), folder.why)),
    );
    lines.extend(removed.iter().map(|path| format!("removed build dir {path}")));
    if !did {
        lines.push("nothing to sweep".to_string());
    }
    lines.push(match build {
        Some(b) => format!("freed {} bytes of build dirs", b.freed_bytes),
        None => "build dirs not swept: no --idle-days".to_string(),
    });
    let unreachable = swept
        .unreachable
        .iter()
        .map(|folder| {
            OutValue::Object(vec![
                ("path".to_string(), OutValue::Text(folder.path.display().to_string())),
                ("why".to_string(), OutValue::Text(folder.why.clone())),
            ])
        })
        .collect();
    let next = if swept.unreachable.is_empty() {
        "nothing to do"
    } else {
        "reach the volume each was on, then sweep again"
    };
    Report {
        verb: "sweep".to_string(),
        exit: ExitCode::Done,
        outcome: if did { "swept" } else { "nothing-to-sweep" }.to_string(),
        lines,
        owner: None,
        next: next.to_string(),
        fields: vec![
            ("deleted".to_string(), OutValue::Texts(swept.deleted.clone())),
            ("gone".to_string(), OutValue::Texts(gone)),
            ("unreachable".to_string(), OutValue::List(unreachable)),
            ("removed".to_string(), OutValue::Texts(removed)),
            ("freed_bytes".to_string(), build.map_or(OutValue::Null, |b| OutValue::Number(b.freed_bytes))),
        ],
    }
}
