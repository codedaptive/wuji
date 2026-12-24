use wuji_types::write_json_string;

use crate::LandRefs;

pub(crate) fn guard_config_text(refs: &LandRefs, chain: Option<&str>, protected: &[String]) -> String {
    let mut out = String::from("{\"origin_branch\":");
    write_json_string(&mut out, &refs.origin_branch);
    out.push_str(",\"integration_branch\":");
    write_json_string(&mut out, &refs.integration_branch);
    out.push_str(",\"remote\":");
    write_json_string(&mut out, &refs.remote);
    if let Some(chain) = chain {
        out.push_str(",\"chain\":");
        write_json_string(&mut out, chain);
    }
    if let Some((first, rest)) = protected.split_first() {
        out.push_str(",\"protected\":[");
        write_json_string(&mut out, first);
        for name in rest {
            out.push(',');
            write_json_string(&mut out, name);
        }
        out.push(']');
    }
    out.push_str("}\n");
    out
}
