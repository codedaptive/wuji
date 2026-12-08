//! A partner as the item text a record holds.

use super::RequestPartner;

/// `"<zone>:<tip>"` for a zone partner, `"<zone>/<request>:<tip>"` for a request partner; partner_item reads it back.
pub(crate) fn partner_text(p: &RequestPartner) -> String {
    match &p.request {
        Some(request) => format!("{}/{request}:{}", p.zone, p.tip.as_str()),
        None => format!("{}:{}", p.zone, p.tip.as_str()),
    }
}
