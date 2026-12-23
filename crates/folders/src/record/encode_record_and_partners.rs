//! A folder record and what its file keeps beside it, its volume, partners and merge, as one line of JSON.

use wuji_types::write_json_string;

use super::partner_text::partner_text;
use super::{encode_folder_record, RecordRead, RequestPartner};

/// encode_folder_record's line for read.record, byte for byte when there is no volume, no partners and no merge;
/// otherwise that line with keys appended after "parent": "volume", the volume as a decimal string, when there is
/// one, then "partners", an array of partner_text items in the order given, when there are any, then, last,
/// "merge", an object of "base" (the hex object id) and "partners" (partner_text items in order), when there is one.
pub(crate) fn encode_record_and_partners(read: &RecordRead) -> String {
    let mut out = encode_folder_record(&read.record);
    if read.volume.is_none() && read.partners.is_empty() && read.merge.is_none() {
        return out;
    }
    out.pop();
    if let Some(volume) = read.volume {
        out.push_str(",\"volume\":");
        write_json_string(&mut out, &volume.to_string());
    }
    if !read.partners.is_empty() {
        out.push_str(",\"partners\":");
        items(&mut out, &read.partners);
    }
    if let Some(merge) = &read.merge {
        out.push_str(",\"merge\":{\"base\":");
        write_json_string(&mut out, merge.base.as_str());
        out.push_str(",\"partners\":");
        items(&mut out, &merge.partners);
        out.push('}');
    }
    out.push('}');
    out
}

/// `partners` as a JSON array of partner_text items.
fn items(out: &mut String, partners: &[RequestPartner]) {
    out.push('[');
    for (i, partner) in partners.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        write_json_string(out, &partner_text(partner));
    }
    out.push(']');
}
