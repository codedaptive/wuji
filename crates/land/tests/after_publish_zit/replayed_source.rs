// codechi:test zit
use git_memory::GitMemory;
use join_memory::{JoinCall, JoinMemory, JoinMemoryAnswer};
use land::after_publish_settling;
use oplog_memory::LogMemory;
use std::path::Path;
use wuji_api::{GitObjects, GitRefs};
use wuji_types::{
    LandRefs, MappedCommit, MappedReplay, Oid, OpenRequest, Receipts, RefUpdate, ReplayResult, Settled,
    UpdateRefsOutcome, ZoneMove, ZoneRequests,
};

fn commit(git: &GitMemory, parents: &[Oid], message: &str) -> Oid {
    let tree = git.tree_of_files(&[]).unwrap();
    git.commit_tree(&tree, parents, message, None, None).unwrap()
}

fn set(git: &GitMemory, name: &str, oid: &Oid) {
    assert_eq!(git.update_refs(&[RefUpdate { refname: name.into(), new: oid.clone(), old: None }]).unwrap(), UpdateRefsOutcome::Updated);
}

#[test]
fn after_publish_moves_the_recorded_source_or_replays_the_later_join() {
    for later in [false, true] {
        let git = GitMemory::new("/repo");
        let log = LogMemory::new(&git);
        let join = JoinMemory::new(&git);
        let base = commit(&git, &[], "base\n");
        let source = commit(&git, &[base.clone()], "source\n");
        let peer = commit(&git, &[base.clone()], "peer\n");
        let replay = commit(&git, &[peer.clone()], "source\n");
        let tip = if later { commit(&git, &[replay.clone()], "joined\n") } else { replay.clone() };
        let squash = commit(&git, &[base], &format!("squash\n\nWuji-Zone: land\nWuji-Squash-Of: {source}\n"));
        let origin = commit(&git, &[peer, squash], "publish\n");
        let new = if later { commit(&git, &[origin.clone()], "joined\n") } else { origin.clone() };
        set(&git, "refs/heads/main", &origin);
        set(&git, "refs/heads/zone/land", &tip);
        let record = format!("refs/wuji/replayed/land/{source}");
        set(&git, &record, &replay);
        if later {
            join.set_answer(JoinMemoryAnswer::ReplayMapped(Ok(Settled { answer: MappedReplay {
                result: ReplayResult::Clean(new.clone()), mapped: vec![MappedCommit { source: tip.clone(), replayed: new.clone() }],
            }, settled: vec![] })));
        }
        let refs = LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() };
        let requests = if later { vec![OpenRequest { name: "r1".into(), base: replay.clone(), tip: tip.clone() }] } else { vec![] };
        let zone = ZoneRequests { zone: "land".into(), requests: requests.clone() };
        let result = after_publish_settling(&git, &log, &join, &refs, &zone, &[], "actor", &Receipts(&|_: &Path| false)).unwrap();
        assert_eq!(join.calls(), if later {
            vec![JoinCall::ReplayMapped {
                base: replay.clone(), tip: "refs/heads/zone/land".into(), onto: origin.clone(),
            }]
        } else { vec![] });
        assert_eq!(result[0].answer, ZoneMove::Moved { zone: "land".into(), old: tip.clone(), new: new.clone(), rebase: requests });
        assert_eq!(git.read_ref("refs/heads/zone/land").unwrap(), Some(new.clone()));
        assert_eq!(git.read_ref(&record).unwrap(), None);
        if later { assert_eq!(git.read_ref(&format!("refs/wuji/replayed/land/{tip}")).unwrap(), Some(new)); }
        assert_eq!(git.read_ref("refs/heads/main").unwrap(), Some(origin));
    }
}
