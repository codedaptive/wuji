//! A record's partner item text back to the partner.

use wuji_types::Oid;

use crate::plan::check_name;

use super::RequestPartner;

/// The partner `item` names: the text before the first ':' is `<zone>` or `<zone>/<request>`, each name passing
/// check_name, and the text after it a git object id. Anything else is refused, naming the item.
pub(crate) fn partner_item(item: &str) -> Result<RequestPartner, String> {
    let refused = || format!("partner {item:?} is not a zone name or <zone>/<request>, ':' and a git object id");
    let (name, tip) = item.split_once(':').ok_or_else(refused)?;
    let (zone, request) = match name.split_once('/') {
        Some((zone, request)) => (zone, Some(request)),
        None => (name, None),
    };
    check_name("zone", zone).map_err(|_| refused())?;
    if let Some(request) = request {
        check_name("request", request).map_err(|_| refused())?;
    }
    Ok(RequestPartner {
        zone: zone.to_string(),
        request: request.map(str::to_string),
        tip: Oid::parse(tip).map_err(|_| refused())?,
    })
}
