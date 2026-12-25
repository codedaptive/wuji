//! One line of the user's savings.jsonl.

use std::path::Path;

use wuji_types::write_json_string;

/// `{"time":…,"repo":R,"folder":…,"verb":…,"output_tokens":X,"baseline_tokens":B,"session":S}` and a newline: these
/// snake_case keys in this order. `repo` (the repository's common git dir) and `session` are JSON null when None.
/// Paths go through to_string_lossy.
pub fn savings_log_line(
    time: &str,
    repo: Option<&Path>,
    folder: &Path,
    verb: &str,
    output_tokens: u64,
    baseline_tokens: u64,
    session: Option<&str>,
) -> String {
    let mut out = String::from("{\"time\":");
    write_json_string(&mut out, time);
    out.push_str(",\"repo\":");
    write_or_null(&mut out, repo.map(Path::to_string_lossy).as_deref());
    out.push_str(",\"folder\":");
    write_json_string(&mut out, &folder.to_string_lossy());
    out.push_str(",\"verb\":");
    write_json_string(&mut out, verb);
    out.push_str(&format!(",\"output_tokens\":{output_tokens},\"baseline_tokens\":{baseline_tokens},\"session\":"));
    write_or_null(&mut out, session);
    out.push_str("}\n");
    out
}

fn write_or_null(out: &mut String, value: Option<&str>) {
    match value {
        Some(value) => write_json_string(out, value),
        None => out.push_str("null"),
    }
}
