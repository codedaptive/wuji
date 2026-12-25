use crate::{encode_op_record, write_json_string, OpRecord};

pub fn encode_valued_record(r: &OpRecord, values: &[(String, String)]) -> String {
    let mut out = encode_op_record(r);
    if values.is_empty() {
        return out;
    }
    out.pop();
    out.push_str(",\"values\":[");
    for (i, (name, value)) in values.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str("{\"name\":");
        write_json_string(&mut out, name);
        out.push_str(",\"value\":");
        write_json_string(&mut out, value);
        out.push('}');
    }
    out.push_str("]}");
    out
}
