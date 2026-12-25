// codechi:test rit
use crate::support::with_land_log;
use wuji_system::System;
use crate::land_restore::support::{Fixture, CHANGE_ID};
use std::path::Path;
use wuji_api::LogOps;
use wuji_api::GitObjects;
use wuji_types::{LandRefs, LockName, Receipts, SquashAnswer, SquashError};

#[test]
fn rit_squash_writes_change_id_zone_and_squash_of_in_that_exact_order_without_a_request_trailer() {
    let f = Fixture::new();
    let refs = LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() };
    let answer = oplog::Log::new(&f.git, oplog_files::Files::at(&f.common).store()).with_lock(&LockName::Land, "land-rit-trailer-order", || {
        crate::support::with_op_log(&f.git, &f.common, |log| log.recover()).map_err(|stop| SquashError::Oplog(stop.error))?;
        with_land_log(&f.git, |log| land::squash_with_commit_hooks_settling(&f.git, log, &join::Join::new(&f.git, log, &System), &refs, "core", "land-rit", None, &Receipts(&|_: &Path| false))).map(|settled| settled.answer)
    }).unwrap();
    let SquashAnswer::Made(made) = answer else { panic!("fixture must write a new squash commit: {answer:?}") };
    assert_eq!(made.change_id.as_str(), CHANGE_ID); assert_eq!(made.source, f.source);
    let info = f.git.commit_info(&made.commit).unwrap();
    let expected = vec![
        format!("Wuji-Change-Id: {CHANGE_ID}"),
        "Wuji-Zone: core".to_string(),
        format!("Wuji-Squash-Of: {}", f.source),
    ];
    let written: Vec<&str> = info.message.lines().filter(|line| line.starts_with("Wuji-")).collect();
    assert_eq!(written, expected);
    assert!(info.message.ends_with(&format!("\n\n{}\n", expected.join("\n"))));
    assert_eq!(f.git.trailers(&info.message).unwrap(), vec![
        ("Wuji-Change-Id".into(), CHANGE_ID.into()),
        ("Wuji-Zone".into(), "core".into()),
        ("Wuji-Squash-Of".into(), f.source.to_string()),
    ]);
    let read = wuji_types::pick_wuji_trailers(&wuji_api::GitObjects::trailers(&f.git, &info.message).unwrap()).unwrap();
    assert_eq!(read.change_id.unwrap().as_str(), CHANGE_ID); assert_eq!(read.zone.as_deref(), Some("core"));
    assert_eq!(read.request, None);
}
