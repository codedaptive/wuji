use crate::partner::Partner;

pub(crate) fn record_first_partners(recorded: &[Partner], current: &[Partner]) -> Vec<Partner> {
    let mut unused: Vec<&Partner> = current.iter().collect();
    let mut ordered = Vec::with_capacity(current.len());
    for held in recorded {
        let found = unused.iter().position(|partner| partner.zone == held.zone && partner.request == held.request);
        if let Some(index) = found {
            ordered.push(unused.remove(index).clone());
        }
    }
    ordered.extend(unused.into_iter().cloned());
    ordered
}
