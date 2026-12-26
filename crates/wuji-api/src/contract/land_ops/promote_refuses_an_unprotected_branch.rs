use crate::contract::LandOwner;
use crate::LandOps;
use wuji_types::{LandRefs, PromoteError};

pub fn promote_refuses_an_unprotected_branch<O: LandOwner>(make: impl Fn() -> O) {
    let refs = LandRefs {
        origin_branch: "main".into(),
        integration_branch: "integration".into(),
        remote: "origin".into(),
    };
    let protected = ["main".to_string(), "integration".to_string()];
    for bad in ["Main", "main-x", ""] {
        let owner = make();
        let result =
            owner.land().promote(&refs, &protected, bad, "1111111111111111111111111111111111111111", "tester");
        match result {
            Err(PromoteError::NotProtected { branch }) => assert_eq!(branch, bad),
            other => panic!("expected NotProtected for {bad:?}, got {other:?}"),
        }
    }
}
