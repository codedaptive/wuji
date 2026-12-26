use verbs::report::partner_label;
use wuji_types::PartnerName;

pub(crate) fn check_partner_names(zone: &str, names: &[PartnerName]) -> Result<(), String> {
    for (at, name) in names.iter().enumerate() {
        let given = partner_label(&name.zone, name.request.as_deref());
        if name.zone == zone {
            return Err(format!("--with {given}: zone {zone} cannot be its own partner"));
        }
        if names[..at].iter().any(|earlier| earlier.zone == name.zone) {
            return Err(format!("--with {given}: zone {} is named twice", name.zone));
        }
    }
    Ok(())
}
