use crate::hotfix::HotfixRemote;
use crate::landing::RemoteStand;
use wuji_types::Oid;

pub(crate) fn decide_hotfix_remote(
    landed: bool,
    remote: Option<&Oid>,
    origin: &Oid,
    stand: Option<&RemoteStand>,
    catch_up: bool,
) -> HotfixRemote {
    if landed {
        return HotfixRemote::Landed;
    }
    if remote == Some(origin) {
        return HotfixRemote::Push { lease: Some(origin.clone()) };
    }
    match stand {
        None => HotfixRemote::TakeIn,
        Some(RemoteStand::Behind { found }) if catch_up => HotfixRemote::Push { lease: found.clone() },
        Some(stand) => HotfixRemote::Stood(stand.clone()),
    }
}
