// codechi:test zit
use git_memory::GitMemory;
use oplog_memory::LogMemory;
use wuji_api::{GitObjects, GitRefs, GitRemote, LogOps};
use wuji_types::{Oid, Op, PushLease, PushOutcome, PushPlan, PushRef, RefMove, RefUpdate, RemoteIntentOutcome, UpdateRefsOutcome};

pub const ACTOR: &str = "zit@checkpoint";
pub const REFNAME: &str = "refs/heads/req/land/r1";
pub const REMOTE: &str = "origin";

pub fn save_push(tip: &Oid) -> PushPlan {
    PushPlan { kind: "save-push".into(), refname: REFNAME.into(), tip: tip.clone(),
        kept: Some("refs/wuji/checkpoints/land/r1/".into()) }
}

pub fn push_plan(refname: &str, tip: &Oid) -> PushPlan {
    PushPlan { kind: "push".into(), refname: refname.into(), tip: tip.clone(), kept: None }
}

pub fn work_and_remote() -> (GitMemory, GitMemory) {
    let work = GitMemory::new("/work");
    let remote = GitMemory::new("/remote");
    work.add_remote(REMOTE, &remote);
    (work, remote)
}

pub fn commit(git: &GitMemory, message: &str, parent: Option<&Oid>) -> Oid {
    let tree = git.tree_of_files(&[]).unwrap();
    git.commit_tree(&tree, &parent.cloned().into_iter().collect::<Vec<_>>(), message, None, None).unwrap()
}

pub fn set(git: &GitMemory, refname: &str, new: &Oid) {
    let update = RefUpdate { refname: refname.into(), new: new.clone(), old: git.read_ref(refname).unwrap() };
    assert_eq!(git.update_refs(&[update]).unwrap(), UpdateRefsOutcome::Updated);
}

pub fn send(git: &GitMemory, remote: &str, refname: &str, id: &Oid) {
    let lease = remote_id(git, remote, refname).map_or(PushLease::Absent, PushLease::At);
    let request = PushRef { refname: refname.into(), new: Some(id.clone()), lease };
    assert_eq!(git.push_labelled(remote, &[request], None, false).unwrap(), vec![PushOutcome::Pushed]);
}

pub fn remote_id(git: &GitMemory, remote: &str, refname: &str) -> Option<Oid> {
    git.ls_remote(remote, &[refname.into()]).unwrap().into_iter()
        .find_map(|(id, name)| (name == refname).then_some(id))
}

pub fn open_checkpoint_intent(log: &LogMemory<'_, GitMemory>, remote: &str, moves: Vec<RefMove>) -> Op {
    let op_id = log.new_op_id();
    let op = Op {
        key: format!("save-push:{REFNAME}:{op_id}"), op_id, kind: "save-push".into(),
        actor: ACTOR.into(), reason: "interrupted checkpoint".into(), at: log.unix_now(), moves,
    };
    assert!(matches!(log.open_remote_intent(&op, remote).unwrap(), RemoteIntentOutcome::Opened(_)));
    op
}
