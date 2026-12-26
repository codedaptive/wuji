//! release_report: the report of a `ccwuji folder release` that join's release_partners_settling answered, or that
//! found no partners to release (SPEC-cli 05).

use wuji_types::ReleaseAnswer;

use verbs::report::{with_moved_first, ExitCode, OutValue, Report};

/// For request `request`, with `moved` (moved_before's line for what the save before the release moved) first among
/// the lines. NotOnPartners: exit 0 "not-on-partners", that the request stands on no partners and nothing changed.
/// Released: exit 0 "released", the line "released <request> from its partners onto <Z>" with Z the new base, next
/// "ccwuji join" (its work is saved and its next join is a plain one); fields from, to, base, files (none).
/// Conflicted: exit 3 "refused", as every exit 3 of release (nothing pauses for resolve here; field files tells it
/// apart), the files, then "the request keeps its partners; its join takes only its own commits onto the zone", owned
/// by the request's set, next "keep the request in its set"; field files.
pub fn release_report(request: &str, answer: &ReleaseAnswer, moved: Option<&str>) -> Report {
    let text = |value: &str| OutValue::Text(value.to_string());
    let (exit, outcome, lines, next, fields) = match answer {
        ReleaseAnswer::NotOnPartners => (
            ExitCode::Done,
            "not-on-partners",
            vec![format!("request {request} stands on no partners"), "nothing changed".to_string()],
            "nothing to do",
            Vec::new(),
        ),
        ReleaseAnswer::Released { from, to, base } => (
            ExitCode::Done,
            "released",
            vec![format!("released {request} from its partners onto {}", base.base)],
            "ccwuji join",
            vec![
                ("from".to_string(), text(from.as_str())),
                ("to".to_string(), text(to.as_str())),
                ("base".to_string(), text(base.base.as_str())),
                ("files".to_string(), OutValue::Texts(Vec::new())),
            ],
        ),
        ReleaseAnswer::Conflicted { files } => {
            let files: Vec<String> = files.iter().map(|file| file.display().to_string()).collect();
            let mut lines = vec![format!("replaying {request}'s own commits onto the zone conflicts on these files:")];
            lines.extend(files.iter().map(|file| format!("  {file}")));
            lines.push("the request keeps its partners; its join takes only its own commits onto the zone".to_string());
            let fields = vec![("files".to_string(), OutValue::Texts(files))];
            (ExitCode::Refused, "refused", lines, "keep the request in its set", fields)
        }
    };
    Report {
        verb: "folder".to_string(),
        exit,
        outcome: outcome.to_string(),
        lines: with_moved_first(moved, lines),
        owner: (exit != ExitCode::Done).then(|| format!("the set that holds request {request}")),
        next: next.to_string(),
        fields,
    }
}
