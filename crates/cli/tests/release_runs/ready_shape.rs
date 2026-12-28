use crate::fixture::{commit_policy, policy, put_remote, remote};
use crate::support::{raw, Fixture, OwnDir, Shape};
use std::path::Path;
use wuji_api::GitRefs;

pub(crate) struct ReadyShape;

impl Shape for ReadyShape {
    type Built = (Fixture, String);
    const MAIN: &'static str = "main";

    fn fresh() -> Self::Built {
        let f = Fixture::fresh();
        remote(&f, "origin");
        let id = commit_policy(&f, &policy("\"origin\""));
        raw(&f.git, &["branch", "develop", &id]);
        raw(&f.git, &["tag", "v3.2.4", &id]);
        for branch in ["refs/heads/develop-3.2.x", "refs/heads/candidate-3.2.x"] {
            raw(&f.git, &["update-ref", branch, f.base.as_str()]);
            put_remote(&f, "origin", branch, f.base.as_str());
        }
        (f, id)
    }

    fn root(built: &Self::Built) -> &Path { &built.0.root }

    fn open(copy: OwnDir) -> Self::Built {
        let mut f = Fixture::copied(copy);
        let policy_id = f.base.as_str().to_owned();
        f.base = f.git.read_ref("refs/heads/develop-3.2.x").unwrap().unwrap();
        (f, policy_id)
    }
}
