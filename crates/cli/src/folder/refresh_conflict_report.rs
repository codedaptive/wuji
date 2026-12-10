//! The refusal of a `ccwuji folder refresh --with` whose merge of the zone's tip with a partner zone's tip conflicts.

use std::path::{Path, PathBuf};

use crate::report::{next_word, ExitCode, OutValue, Report};

/// Exit 3 "refused": the merge of `zone` with `partner` conflicts on `files` (one line each, indented two spaces),
/// then that the zone folder at `folder` is unchanged. The coordinators of both zones own it; the next step refreshes
/// the zone folder without --with that partner, or repeats once the zones agree on those files, the partner after
/// --with going in as a fill-in word (report::next_word: one shell word in plain, raw in --json). Fields: partner, then
/// files.
pub fn refresh_conflict_report(zone: &str, folder: &Path, partner: &str, files: &[PathBuf]) -> Report {
    let files: Vec<String> = files.iter().map(|file| file.display().to_string()).collect();
    let mut lines = vec![format!("the merge of zone {zone} with partner {partner} conflicts on these files:")];
    lines.extend(files.iter().map(|file| format!("  {file}")));
    lines.push(format!("nothing changed: the zone folder {} is as it was", folder.display()));
    Report {
        verb: "folder".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines,
        owner: Some(format!("the coordinators of zones {zone} and {partner}")),
        next: format!(
            "refresh the zone folder without --with {}, or repeat once zones {zone} and {partner} agree on these \
             files",
            next_word(partner)
        ),
        fields: vec![
            ("partner".to_string(), OutValue::Text(partner.to_string())),
            ("files".to_string(), OutValue::Texts(files)),
        ],
    }
}
