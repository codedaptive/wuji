use super::merge_store_write;
use crate::release::plan::{ReleaseStore, StoreResult, StoreWrite};

fn local(write: StoreWrite, guarded: &[&str]) -> StoreResult {
    StoreResult { store: ReleaseStore::Local, write, guarded: guarded.iter().map(|name| name.to_string()).collect() }
}

fn origin(write: StoreWrite) -> StoreResult {
    StoreResult { store: ReleaseStore::Remote("origin".to_string()), write, guarded: Vec::new() }
}

fn stale() -> StoreWrite {
    StoreWrite::Stale { refname: "refs/heads/develop-3.3.x".to_string() }
}

#[test]
fn merge_store_write_keeps_an_earlier_write_unless_the_store_writes_again() {
    let written = local(StoreWrite::Written, &["develop-3.3.x"]);
    let rows = [
        ("written then nothing to write stays written", vec![written.clone()], local(StoreWrite::NothingToWrite, &[]), written.clone()),
        ("written then not reached stays written", vec![written.clone()], local(StoreWrite::NotReached, &[]), written.clone()),
        ("written then stale is written", vec![written.clone()], local(stale(), &["candidate-3.3.x"]), written.clone()),
        ("written then written again is the later write", vec![written.clone()], local(StoreWrite::Written, &[]), local(StoreWrite::Written, &[])),
        ("not reached then written is written", vec![local(StoreWrite::NotReached, &[])], local(StoreWrite::Written, &[]), local(StoreWrite::Written, &[])),
        ("stale then not reached is not reached", vec![local(stale(), &[])], local(StoreWrite::NotReached, &[]), local(StoreWrite::NotReached, &[])),
        ("another store's write is not kept", vec![written.clone()], origin(StoreWrite::NotReached), origin(StoreWrite::NotReached)),
        ("no earlier result gives the later one", vec![], local(StoreWrite::NothingToWrite, &[]), local(StoreWrite::NothingToWrite, &[])),
    ];
    let failures: Vec<String> = rows
        .into_iter()
        .filter_map(|(name, earlier, later, want)| {
            let got = merge_store_write(&earlier, later);
            (got != want).then(|| format!("{name}: got {got:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
