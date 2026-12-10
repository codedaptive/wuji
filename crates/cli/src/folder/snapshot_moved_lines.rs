//! snapshot_moved_lines: a refusal's lines once a snapshot taken before it moved the snapshot ref (SPEC-cli 05
//! folder remove --drop): the moved line leads and the closing line says nothing else changed.

const NOTHING: &str = "nothing changed";
const NOTHING_ELSE: &str = "nothing else changed";

/// `lines` as they are when `moved` is None. Otherwise `moved` first, then `lines` with each line exactly
/// "nothing changed" made "nothing else changed"; with `closes`, "nothing else changed" is added last when no line
/// was "nothing changed".
pub(crate) fn snapshot_moved_lines(moved: Option<&str>, lines: Vec<String>, closes: bool) -> Vec<String> {
    let Some(moved) = moved else {
        return lines;
    };
    let had_closing = lines.iter().any(|line| line == NOTHING);
    let mut out = vec![moved.to_string()];
    out.extend(lines.into_iter().map(|line| if line == NOTHING { NOTHING_ELSE.to_string() } else { line }));
    if closes && !had_closing {
        out.push(NOTHING_ELSE.to_string());
    }
    out
}
