//! A zone record's "merge" value back to the merge its folder stands on.

use wuji_types::Oid;

use super::partner_item::partner_item;
use super::{FolderKind, RecordJsonValue, RecordedBase, RequestPartner};

/// The merge in `slot`, the "merge" key's value or None when absent, on a record of kind `kind`. Only a zone record
/// may have the key. When present it is an object with exactly the keys "base", a git object id, and "partners", a
/// non-empty array of "<zone>:<tip>" items (partner_item), each key once. A request partner's
/// "<zone>/<request>:<tip>" item is refused here: a zone folder stands on partner zones only. Absent means no merge.
pub(crate) fn record_merge(slot: Option<RecordJsonValue>, kind: FolderKind) -> Result<Option<RecordedBase>, String> {
    let Some(value) = slot else {
        return Ok(None);
    };
    match kind {
        FolderKind::Request => return Err("\"merge\" key on a request record".to_string()),
        FolderKind::Attempt(_) => return Err("\"merge\" key on an attempt record".to_string()),
        FolderKind::Zone => {}
    }
    let RecordJsonValue::Object(members) = value else {
        return Err("merge is not an object".to_string());
    };
    let (mut base, mut partners) = (None, None);
    for (name, value) in members {
        let slot = match name.as_str() {
            "base" => &mut base,
            "partners" => &mut partners,
            _ => return Err(format!("unknown key {name:?} in merge")),
        };
        if slot.replace(value).is_some() {
            return Err(format!("key {name:?} appears twice in merge"));
        }
    }
    Ok(Some(RecordedBase { base: merge_base(base)?, partners: merge_partners(partners)? }))
}

/// The merge's "base" value as a git object id.
fn merge_base(slot: Option<RecordJsonValue>) -> Result<Oid, String> {
    match slot {
        Some(RecordJsonValue::String(text)) => {
            Oid::parse(&text).map_err(|_| format!("merge base {text:?} is not a git object id"))
        }
        Some(_) => Err("merge base is not a string".to_string()),
        None => Err("missing key \"base\" in merge".to_string()),
    }
}

/// The merge's "partners" value as zone partners: a non-empty array of "<zone>:<tip>" items. A request partner's
/// item is refused, naming it.
fn merge_partners(slot: Option<RecordJsonValue>) -> Result<Vec<RequestPartner>, String> {
    let items = match slot {
        Some(RecordJsonValue::Strings(items)) if !items.is_empty() => items,
        Some(RecordJsonValue::Strings(_)) => return Err("merge partners is empty".to_string()),
        Some(_) => return Err("merge partners is not an array of strings".to_string()),
        None => return Err("missing key \"partners\" in merge".to_string()),
    };
    items
        .iter()
        .map(|item| match partner_item(item)? {
            RequestPartner { request: Some(_), .. } => {
                Err(format!("merge partner {item:?} names a request; a zone folder's merge holds zones only"))
            }
            partner => Ok(partner),
        })
        .collect()
}
