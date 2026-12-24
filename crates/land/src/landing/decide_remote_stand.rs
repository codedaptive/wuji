use crate::landing::RemoteStand;
use wuji_types::Oid;

pub(crate) fn decide_remote_stand(
    found: Option<Oid>,
    contains_expected: bool,
    behind_expected: bool,
) -> Option<RemoteStand> {
    let Some(found) = found else {
        return Some(RemoteStand::Behind { found: None });
    };
    if contains_expected {
        return None;
    }
    if behind_expected {
        return Some(RemoteStand::Behind { found: Some(found) });
    }
    Some(RemoteStand::Diverged { found })
}
