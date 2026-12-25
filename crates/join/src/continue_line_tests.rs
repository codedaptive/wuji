// codechi:test zut
use super::replay_commit_tests::commit;
use crate::continue_line::continue_line;
use git_memory::GitMemory;
use wuji_types::{ContinueLine, JoinError, Oid};

struct Line {
    git: GitMemory,
    root: Oid,
    paused: Oid,
    one: Oid,
    partner_one: Oid,
    partner_two: Oid,
    bridge: Oid,
    tip: Oid,
}

impl Line {
    fn new() -> Self {
        let git = GitMemory::new("repo");
        let root = commit(&git, &[], "root", &[]);
        let paused = commit(&git, &[&root], "paused", &[]);
        let one = commit(&git, &[&paused], "one", &[]);
        let partner_one = commit(&git, &[&root], "partner one", &[]);
        let partner_two = commit(&git, &[&partner_one], "partner two", &[]);
        let bridge = commit(&git, &[&one, &partner_two], "bridge", &[]);
        let tip = commit(&git, &[&bridge], "tip", &[]);
        Self { git, root, paused, one, partner_one, partner_two, bridge, tip }
    }
}

fn continue_line_rows(case: usize) {
    let f = Line::new();
    let rows = [
        (&f.paused, vec![f.partner_two.clone(), f.bridge.clone(), f.partner_one.clone(), f.one.clone(), f.tip.clone()], &f.tip,
            Ok(ContinueLine { replay: vec![f.bridge.clone(), f.one.clone(), f.tip.clone()], not_replayed: vec![f.partner_two.clone(), f.partner_one.clone()] })),
        (&f.paused, vec![f.one.clone(), f.bridge.clone(), f.tip.clone()], &f.tip,
            Ok(ContinueLine { replay: vec![f.one.clone(), f.bridge.clone(), f.tip.clone()], not_replayed: vec![] })),
        (&f.tip, vec![f.one.clone(), f.partner_one.clone()], &f.tip,
            Ok(ContinueLine { replay: vec![], not_replayed: vec![f.one.clone(), f.partner_one.clone()] })),
        (&f.partner_two, vec![f.bridge.clone()], &f.tip,
            Err(JoinError::PausedOffLine { paused: f.partner_two.clone(), tip: f.tip.clone() })),
        (&f.paused, vec![f.one.clone()], &f.root,
            Err(JoinError::PausedOffLine { paused: f.paused.clone(), tip: f.root.clone() })),
    ];
    let (paused, remaining, tip, expected) = &rows[case];
    assert_eq!(continue_line(&f.git, paused, remaining, tip), *expected);
}

macro_rules! row {
    ($name:ident, $case:expr) => {
        #[test]
        fn $name() { continue_line_rows($case); }
    };
}
row!(continue_line_bridge_partners, 0);
row!(continue_line_only_line_commits, 1);
row!(continue_line_paused_at_tip, 2);
row!(continue_line_paused_on_partner, 3);
row!(continue_line_empty_first_parent_range, 4);
