use std::path::PathBuf;

use verbs::report::{ExitCode, OutValue};
use wuji_types::Oid;

use crate::join::AnswerPart;

pub(crate) fn files_written_part(
    commit: &Oid,
    files: &[PathBuf],
    skipped: &[PathBuf],
    gitlinks: &[PathBuf],
    moved: Option<&str>,
) -> AnswerPart {
    let texts = |paths: &[PathBuf]| paths.iter().map(|path| path.display().to_string()).collect::<Vec<_>>();
    let refs = moved.map_or("no ref moved".to_string(), |moved| format!("{moved}; no other ref moved"));
    let mut lines =
        vec![format!("files written: the conflicted versions of commit {commit}, markers included; {refs}")];
    lines.extend(texts(files).into_iter().map(|path| format!("  {path}")));
    lines.extend(texts(skipped).into_iter().map(|path| format!("skipped (no version in the conflicted tree): {path}")));
    lines.extend(
        texts(gitlinks)
            .into_iter()
            .map(|path| format!("submodule {path}: set its commit in the folder, then ccwuji resolve")),
    );
    AnswerPart {
        lines,
        fields: vec![
            ("commit".to_string(), OutValue::Text(commit.to_string())),
            ("files".to_string(), OutValue::Texts(texts(files))),
            ("skipped".to_string(), OutValue::Texts(texts(skipped))),
            ("gitlinks".to_string(), OutValue::Texts(texts(gitlinks))),
        ],
        exit: ExitCode::Conflict,
        outcome: "files-written",
        next: "fix the files, then ccwuji resolve",
    }
}
