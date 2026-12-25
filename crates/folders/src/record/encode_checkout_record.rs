use wuji_types::{write_json_string, write_json_strings};

use super::CheckoutRead;

pub(crate) fn encode_checkout_record(read: &CheckoutRead) -> String {
    let mut out = String::from("{\"kind\":\"checkout\",\"branch\":");
    write_json_string(&mut out, &read.record.branch);
    out.push_str(",\"parent\":");
    write_json_string(&mut out, &read.record.parent);
    out.push_str(",\"base\":");
    write_json_string(&mut out, read.record.base.as_str());
    out.push_str(",\"paths\":");
    write_json_strings(&mut out, &read.record.paths);
    out.push_str(",\"actor\":");
    write_json_string(&mut out, &read.record.actor);
    if let Some(volume) = read.volume {
        out.push_str(",\"volume\":");
        write_json_string(&mut out, &volume.to_string());
    }
    out.push('}');
    out
}
