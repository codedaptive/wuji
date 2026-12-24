use crate::contract::commit;
use crate::{GitObjects, GitRefs, GitRemote};
use wuji_types::{PushLease, PushRef};

const EXPECTED: &str = "fatal: 'nosuchremote' does not appear to be a git repository\nfatal: Could not read from remote repository.\n\nPlease make sure you have the correct access rights\nand the repository exists.";

pub fn unknown_remote_name_is_unreachable<G, K>(make: impl Fn() -> (G, G, String, K))
where
    G: GitRemote + GitObjects + GitRefs,
{
    let (g, _remote, _name, _keep) = make();
    let id = commit(&g, &[], &[], "root");
    let branch = "refs/heads/topic";
    let errors = [
        ("ls_remote", g.ls_remote("nosuchremote", &[]).unwrap_err()),
        ("push_labelled", g.push_labelled("nosuchremote", &[PushRef {
            refname: branch.into(), new: Some(id), lease: PushLease::Unleased,
        }], None, false).unwrap_err()),
        ("fetch_ref", g.fetch_ref("nosuchremote", branch, branch).unwrap_err()),
    ];
    for (op, err) in &errors {
        assert_eq!(err.code, Some(128), "{op}: {errors:#?}");
        assert_eq!(err.stderr, EXPECTED, "{op}: {errors:#?}");
        assert!(err.is_unreachable(), "{op}: {errors:#?}");
    }
}
