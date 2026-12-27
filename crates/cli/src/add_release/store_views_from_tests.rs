// codechi:test zut

use land::{BranchState, ReleaseStore, StoreBranch, StoreResult, StoreWrite};
use wuji_types::Oid;

use super::{store_views_from, BranchView, ReleaseOutcome, StoreView};

const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

fn copy(store: &ReleaseStore, role: &str, state: land::BranchState, found: Option<&str>) -> StoreBranch {
    StoreBranch {
        store: store.clone(),
        role: role.to_string(),
        branch: format!("{role}-1.3.x"),
        state,
        found: found.map(|hex| Oid::parse(hex).unwrap()),
    }
}

fn view(store: &str, result: ReleaseOutcome, branches: [(&str, BranchState, Option<&str>); 2]) -> StoreView {
    StoreView {
        store: store.to_string(),
        reachable: true,
        result: Some(result),
        branches: branches
            .into_iter()
            .map(|(name, state, id)| BranchView { name: name.to_string(), state, id: id.map(str::to_string) })
            .collect(),
    }
}

#[test]
fn store_views_from_groups_land_branches_by_store_with_each_result() {
    let local = ReleaseStore::Local;
    let origin = ReleaseStore::Remote("origin".to_string());
    let mirror = ReleaseStore::Remote("mirror".to_string());
    let branches = vec![
        copy(&local, "develop", land::BranchState::Created, Some(A)),
        copy(&local, "candidate", land::BranchState::Stale, Some(B)),
        copy(&origin, "develop", land::BranchState::Present, Some(A)),
        copy(&origin, "candidate", land::BranchState::Divergent, Some(B)),
        copy(&mirror, "develop", land::BranchState::Absent, None),
        copy(&mirror, "candidate", land::BranchState::Unknown, Some(B)),
    ];
    let failed = land::ReleaseOutcome::PushFailed { remote: "mirror".to_string(), git_line: "fatal".to_string() };
    let expected = vec![
        view(
            "local",
            ReleaseOutcome::Opened,
            [
                ("develop-1.3.x", BranchState::Created, Some("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")),
                ("candidate-1.3.x", BranchState::Stale, Some("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb")),
            ],
        ),
        view(
            "origin",
            ReleaseOutcome::AlreadyOpen,
            [
                ("develop-1.3.x", BranchState::Present, Some("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")),
                ("candidate-1.3.x", BranchState::Divergent, Some("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb")),
            ],
        ),
        view(
            "mirror",
            ReleaseOutcome::PushFailed,
            [
                ("develop-1.3.x", BranchState::Absent, None),
                ("candidate-1.3.x", BranchState::Unknown, Some("bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb")),
            ],
        ),
    ];
    let stores = [
        StoreResult { store: local, write: StoreWrite::Written, guarded: vec![] },
        StoreResult { store: origin, write: StoreWrite::NothingToWrite, guarded: vec![] },
        StoreResult { store: mirror, write: StoreWrite::Failed { git_line: "fatal".into() }, guarded: vec![] },
    ];
    assert_eq!(store_views_from(&stores, &branches, &failed), expected);
}
