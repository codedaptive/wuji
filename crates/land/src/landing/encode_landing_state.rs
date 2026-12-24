use crate::landing::{LandingMember, LandingState};
use std::fmt::Write;
use wuji_types::write_json_string;

pub(crate) fn encode_landing_state(state: &LandingState) -> String {
    let mut out = if state.earlier.is_empty() { one_landing(state) } else { batch(state) };
    if let Some(pending) = &state.pending {
        let _ = write!(out, ",\"pending\":\"{pending}\"");
    }
    out.push_str("}\n");
    out
}

fn one_landing(state: &LandingState) -> String {
    let mut out = String::from("{");
    names(&mut out, &state.newest);
    let _ = write!(
        out,
        ",\"squash\":\"{}\",\"origin_at_start\":\"{}\",\"integration\":\"{}\"",
        state.newest.squash, state.origin_at_start, state.newest.integration
    );
    resolution(&mut out, &state.newest);
    out
}

fn batch(state: &LandingState) -> String {
    let mut out = format!("{{\"origin_at_start\":\"{}\",\"landings\":[", state.origin_at_start);
    for (index, member) in state.members().enumerate() {
        if index > 0 {
            out.push(',');
        }
        out.push('{');
        names(&mut out, member);
        let _ = write!(out, ",\"squash\":\"{}\",\"integration\":\"{}\"", member.squash, member.integration);
        resolution(&mut out, member);
        out.push('}');
    }
    out.push(']');
    out
}

fn names(out: &mut String, member: &LandingMember) {
    out.push_str("\"change_id\":");
    write_json_string(out, member.change_id.as_str());
    out.push_str(",\"zone\":");
    write_json_string(out, &member.zone);
    if let Some(request) = &member.request {
        out.push_str(",\"request\":");
        write_json_string(out, request);
    }
}

fn resolution(out: &mut String, member: &LandingMember) {
    let Some(resolution) = &member.resolution else { return };
    let _ = write!(out, ",\"resolution\":\"{}\",\"resolved\":[", resolution.commit);
    for (index, path) in resolution.paths.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        write_json_string(out, &path.to_string_lossy());
    }
    out.push(']');
}
