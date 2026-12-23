//! write_partners: a base's partners as the JSON array both wuji-join.json and a join op's base values hold.
//! No sibling test: encode_request_base_tests and encode_join_state_tests check its text through their encoders,
//! its two callers.

use crate::partner::Partner;
use wuji_types::write_json_string;
use std::fmt::Write;

/// Appends `[{"zone":<string>,"tip":"<hex>"},...]` to `out` with no whitespace, the partners in order. A request
/// partner adds `"request":<string>` between zone and tip; a zone partner writes no request member, so text written
/// before partners could name a request reads unchanged. Names are written by write_json_string.
pub(crate) fn write_partners(out: &mut String, partners: &[Partner]) {
    out.push('[');
    for (i, partner) in partners.iter().enumerate() {
        out.push_str(if i > 0 { ",{\"zone\":" } else { "{\"zone\":" });
        write_json_string(out, &partner.zone);
        if let Some(request) = &partner.request {
            out.push_str(",\"request\":");
            write_json_string(out, request);
        }
        // Writing to a String cannot fail. Ids are hex, so they need no escaping.
        let _ = write!(out, ",\"tip\":\"{}\"}}", partner.tip);
    }
    out.push(']');
}
