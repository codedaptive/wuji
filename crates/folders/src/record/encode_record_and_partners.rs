//! A folder record, its volume and its partners as one line of JSON.

use oplog::write_json_string;

use super::{encode_folder_record, FolderRecord, RequestPartner};

/// encode_folder_record's line for `record`, byte for byte when there is no `volume` and `partners` is empty;
/// otherwise that line with keys appended after "parent": "volume", the volume as a decimal string, when there is
/// one, then "partners", an array of "<zone>:<tip>" strings in the order given, when there are any.
pub(crate) fn encode_record_and_partners(
    record: &FolderRecord,
    volume: Option<u64>,
    partners: &[RequestPartner],
) -> String {
    let mut out = encode_folder_record(record);
    if volume.is_none() && partners.is_empty() {
        return out;
    }
    out.pop();
    if let Some(volume) = volume {
        out.push_str(",\"volume\":");
        write_json_string(&mut out, &volume.to_string());
    }
    if !partners.is_empty() {
        out.push_str(",\"partners\":[");
        for (i, partner) in partners.iter().enumerate() {
            if i > 0 {
                out.push(',');
            }
            write_json_string(&mut out, &format!("{}:{}", partner.zone, partner.tip.as_str()));
        }
        out.push(']');
    }
    out.push('}');
    out
}
