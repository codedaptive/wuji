// codechi:test zut
use crate::{FoldersMemory, FoldersMemoryAnswer as Answer};
use wuji_api::FoldersOps;
use wuji_types::{SetAsideSwept, SweepBuildOutcome};

fn built(freed_bytes: u64) -> SweepBuildOutcome {
    SweepBuildOutcome { removed: Vec::new(), freed_bytes, unreadable: Vec::new() }
}

#[test]
fn set_answer() {
    let folders = FoldersMemory::new();
    let swept = SetAsideSwept { deleted: vec!["old".into()], left: Vec::new() };
    folders.set_answer(Answer::SweepBuild(Ok(built(1))));
    folders.set_answer(Answer::SweepSetAside(Ok(swept.clone())));
    folders.set_answer(Answer::SweepBuild(Ok(built(2))));
    assert_eq!(folders.sweep_build(9, 3).unwrap(), built(1), "first set");
    assert_eq!(folders.sweep_build(9, 3).unwrap(), built(2), "second set");
    assert_eq!(folders.sweep_set_aside().unwrap(), swept, "other method");
}
