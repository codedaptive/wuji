//! A record's "partners" value back to the partners.
//! No unit test: decode_record_and_partners_tests covers it (kind, array and item refusals); partner_item_tests
//! covers the item text.

use super::partner_item::partner_item;
use super::{FolderKind, RecordJsonValue, RequestPartner};

/// The partners in `slot`, the "partners" key's value or None when absent, on a record of kind `kind`. Only a
/// request record may have the key, and when present it holds at least one item, "<zone>:<tip>" for a zone partner
/// or "<zone>/<request>:<tip>" for a request partner, as partner_item reads it. Absent means no partners.
pub(crate) fn record_partners(
    slot: Option<RecordJsonValue>,
    kind: FolderKind,
) -> Result<Vec<RequestPartner>, String> {
    let Some(value) = slot else {
        return Ok(Vec::new());
    };
    match kind {
        FolderKind::Zone => return Err("\"partners\" key on a zone record".to_string()),
        FolderKind::Attempt(_) => return Err("\"partners\" key on an attempt record".to_string()),
        FolderKind::Request => {}
    }
    let RecordJsonValue::Strings(items) = value else {
        return Err("partners is not an array of strings".to_string());
    };
    if items.is_empty() {
        return Err("partners is empty; a record with no partners has no \"partners\" key".to_string());
    }
    items.iter().map(|item| partner_item(item)).collect()
}
