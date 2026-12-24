use crate::after_publish::ZoneReplayPause;
use std::fmt::Write;
use std::path::PathBuf;
use wuji_types::{write_json_string, RefMove};

pub(crate) fn encode_zone_replay_pause(pause: &ZoneReplayPause) -> Result<String, PathBuf> {
    let mut out = String::from("{\"zone\":");
    write_json_string(&mut out, &pause.zone);
    let ids = [
        ("tip", &pause.tip),
        ("origin", &pause.origin),
        ("commit", &pause.commit),
        ("replayed_tip", &pause.replayed_tip),
        ("tree", &pause.tree),
    ];
    for (name, id) in ids {
        let _ = write!(out, ",\"{name}\":\"{id}\"");
    }
    out.push_str(",\"files\":");
    write_paths(&mut out, &pause.files)?;
    out.push_str(",\"resolved\":");
    write_paths(&mut out, &pause.resolved)?;
    out.push_str(",\"remaining\":[");
    for (i, id) in pause.remaining.iter().enumerate() {
        let _ = write!(out, "{}\"{id}\"", separator(i));
    }
    out.push_str("],\"mapped\":[");
    for (i, mapped) in pause.mapped.iter().enumerate() {
        let _ = write!(out, "{}{{\"source\":\"{}\",\"replayed\":\"{}\"}}", separator(i), mapped.source, mapped.replayed);
    }
    out.push_str("],\"deletes\":");
    write_moves(&mut out, &pause.deletes);
    out.push_str(",\"writes\":");
    write_moves(&mut out, &pause.writes);
    out.push_str("}\n");
    Ok(out)
}

fn write_paths(out: &mut String, paths: &[PathBuf]) -> Result<(), PathBuf> {
    out.push('[');
    for (i, path) in paths.iter().enumerate() {
        out.push_str(separator(i));
        write_json_string(out, path.to_str().ok_or_else(|| path.clone())?);
    }
    out.push(']');
    Ok(())
}

fn write_moves(out: &mut String, moves: &[RefMove]) {
    out.push('[');
    for (i, step) in moves.iter().enumerate() {
        out.push_str(separator(i));
        out.push_str("{\"refname\":");
        write_json_string(out, &step.refname);
        let _ = match &step.old {
            Some(old) => write!(out, ",\"old\":\"{old}\""),
            None => write!(out, ",\"old\":null"),
        };
        let _ = write!(out, ",\"new\":\"{}\"}}", step.new);
    }
    out.push(']');
}

fn separator(index: usize) -> &'static str {
    if index > 0 { "," } else { "" }
}
