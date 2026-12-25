// codechi:test zut
use crate::test_values::{oid, refs};
use crate::{LandMemory, LandMemoryAnswer};
use wuji_api::LandOps;

#[test]
fn set_answer() {
    let land = LandMemory::new();
    land.set_answer(LandMemoryAnswer::CulpritResolution(Ok(Some(oid("1")))));
    land.set_answer(LandMemoryAnswer::PublishedZoneSquash(Ok(Some(oid("2")))));
    land.set_answer(LandMemoryAnswer::CulpritResolution(Ok(Some(oid("3")))));
    assert_eq!(land.culprit_resolution(&oid("a")).unwrap(), Some(oid("1")), "first set");
    assert_eq!(land.culprit_resolution(&oid("a")).unwrap(), Some(oid("3")), "second set");
    assert_eq!(land.published_zone_squash(&refs(), "land").unwrap(), Some(oid("2")), "other method");
}
