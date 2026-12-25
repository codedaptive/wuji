//! check_partner_names: the usage rules on a line's `--with` partners (SPEC-cli 05, `folder request`, ADR 0047).

use wuji_types::PartnerName;

/// Refuses the first partner, in the order given, that is `zone` itself or one of its requests (a request of the zone
/// itself is the zone itself), or whose zone an earlier partner already named, as a zone or by a request. The Err is
/// the reason and names that zone.
pub(crate) fn check_partner_names(zone: &str, names: &[PartnerName]) -> Result<(), String> {
    for (at, name) in names.iter().enumerate() {
        let given = match &name.request {
            Some(request) => format!("{}/{request}", name.zone),
            None => name.zone.clone(),
        };
        if name.zone == zone {
            return Err(format!("--with {given}: zone {zone} cannot be its own partner"));
        }
        if names[..at].iter().any(|earlier| earlier.zone == name.zone) {
            return Err(format!("--with {given}: zone {} is named twice", name.zone));
        }
    }
    Ok(())
}
