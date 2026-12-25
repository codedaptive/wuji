use std::path::Path;
use wuji_types::{
    ChangeId, EvidenceRule, LandRefs, Oid, OpenRequest, Settled, Squash, ZoneReplayPause, ZoneRequests,
};

pub(crate) fn oid(digit: &str) -> Oid {
    Oid::parse(&digit.repeat(40)).unwrap()
}

pub(crate) fn change_id(letter: &str) -> ChangeId {
    ChangeId::parse(&letter.repeat(32)).unwrap()
}

pub(crate) fn none(_: &Path) -> bool {
    false
}

pub(crate) fn refs() -> LandRefs {
    LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() }
}

pub(crate) fn squash(digit: &str) -> Squash {
    Squash { commit: oid(digit), change_id: change_id("k"), source: oid("e"), requests: vec!["wo-1".into()] }
}

pub(crate) fn rule(name: &str) -> EvidenceRule {
    EvidenceRule { land: vec![name.into()], publish: Vec::new() }
}

pub(crate) fn open_request(name: &str) -> OpenRequest {
    OpenRequest { name: name.into(), base: oid("1"), tip: oid("2") }
}

pub(crate) fn zone_requests(zone: &str) -> ZoneRequests {
    ZoneRequests { zone: zone.into(), requests: vec![open_request("wo-1")] }
}

pub(crate) fn settled<T>(answer: T) -> Settled<T> {
    Settled { answer, settled: vec!["s.txt".into()] }
}

pub(crate) fn pause(zone: &str) -> ZoneReplayPause {
    ZoneReplayPause {
        zone: zone.into(),
        tip: oid("1"),
        origin: oid("2"),
        commit: oid("3"),
        replayed_tip: oid("4"),
        tree: oid("5"),
        files: vec!["c.txt".into()],
        resolved: Vec::new(),
        remaining: vec![oid("6")],
        mapped: Vec::new(),
        deletes: Vec::new(),
        writes: Vec::new(),
    }
}
