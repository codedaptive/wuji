use crate::contract::{commit, label, push_request, pushed_branch};
use crate::{GitObjects, GitRefs, GitRemote};
use wuji_types::{Oid, PushLease, PushOutcome, PushRef};

const TOPIC: &str = "refs/heads/topic";
const OTHER: &str = "refs/heads/other";
const TRACKING: &str = "refs/remotes/";

type Row<G> = (&'static str, fn(&G, Oid) -> Vec<PushRef>, bool);

pub fn push_labelled_refused_moves_no_tracking_ref<G, K>(make: impl Fn() -> (G, G, String, K))
where
    G: GitRemote + GitObjects + GitRefs,
{
    let rows: [Row<G>; 3] = [
        ("stale lease", |g, id| vec![push_request(TOPIC, &commit(g, &[], &[id], "next"))], false),
        ("non-fast-forward", |g, _| {
            let unrelated = commit(g, &[("b", b"other")], &[], "unrelated");
            vec![PushRef { refname: TOPIC.into(), new: Some(unrelated), lease: PushLease::Unleased }]
        }, false),
        ("atomic one refused", |g, id| {
            let next = commit(g, &[], &[id], "next");
            vec![push_request(TOPIC, &next), push_request(OTHER, &next)]
        }, true),
    ];
    for (row, requests, atomic) in rows {
        let (g, _remote, name, _keep) = make();
        let id = pushed_branch(&g, &name, TOPIC);
        let before = g.list_refs(TRACKING).unwrap();
        let requests = requests(&g, id);
        let outcomes = g.push_labelled(&name, &requests, Some(&label()), atomic).unwrap();
        assert_eq!(outcomes.len(), requests.len(), "{row}");
        assert!(outcomes.iter().all(|outcome| matches!(outcome, PushOutcome::Refused(_))), "{row}: {outcomes:?}");
        assert_eq!(g.list_refs(TRACKING).unwrap(), before, "{row}");
    }
}
