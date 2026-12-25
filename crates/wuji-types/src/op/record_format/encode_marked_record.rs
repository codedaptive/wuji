use crate::{encode_valued_record, write_json_string, OpRecord};

pub fn encode_marked_record(
    r: &OpRecord,
    values: &[(String, String)],
    remote: Option<&str>,
) -> String {
    let mut out = encode_valued_record(r, values);
    let Some(name) = remote else {
        return out;
    };
    out.pop();
    out.push_str(",\"remote\":");
    write_json_string(&mut out, name);
    out.push('}');
    out
}
