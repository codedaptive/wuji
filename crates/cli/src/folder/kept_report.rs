//! The report of a `ccwuji folder keep` that kept an attempt, or finished the request folder's move a killed keep
//! left undone.

use std::path::PathBuf;

use wuji_types::Oid;

use super::with_remade_lines;
use verbs::report::{ExitCode, OutValue, Report};

pub fn kept_report(k: u32, old: &Oid, new: &Oid, remade: &[PathBuf], finished: bool) -> Report {
    let (old, new) = (old.as_str(), new.as_str());
    with_remade_lines(
        Report {
            verb: "folder".to_string(),
            exit: ExitCode::Done,
            outcome: if finished { "already-done" } else { "kept" }.to_string(),
            lines: vec![
                if finished {
                    format!("attempt {k} was kept before: the request branch had moved from {old} to {new}")
                } else {
                    format!("kept attempt {k}: the request branch moved from {old} to {new}")
                },
                format!("the request folder holds attempt {k}'s work; the attempt folders and try branches are gone"),
            ],
            owner: None,
            next: "go on with the request in its own folder".to_string(),
            fields: vec![
                ("k".to_string(), OutValue::Number(u64::from(k))),
                ("old".to_string(), OutValue::Text(old.to_string())),
                ("new".to_string(), OutValue::Text(new.to_string())),
                ("remade".to_string(), OutValue::Texts(remade.iter().map(|path| path.display().to_string()).collect())),
            ],
        },
        remade,
    )
}
