use crate::contract::LandOwner;
use crate::LandOps;
use wuji_types::{BackupError, LandRefs};

pub fn restore_backup_refuses_a_bad_host<O: LandOwner>(make: impl Fn() -> O) {
    let refs = LandRefs {
        origin_branch: "main".into(),
        integration_branch: "integration".into(),
        remote: "origin".into(),
    };
    for bad in ["", "a/b"] {
        let owner = make();
        let result = owner.land().restore_backup(&refs, bad, "tester");
        match result {
            Err(BackupError::BadHost(host)) => assert_eq!(host, bad),
            other => panic!("expected BadHost for {bad:?}, got {other:?}"),
        }
    }
}
