use crate::contract::{checkout, tree};
use crate::{GitFolder, GitObjects, GitRefs, GitRepo};
use wuji_types::{HookedCommitOutcome, HookedCommitRefusal};

pub fn commit_with_hooks_with_a_refusing_hook_is_refused<G, K, W>(
    make: impl Fn() -> (G, K, W),
    refuse: impl Fn(&G, &'static str, i32, &str),
) where
    G: GitFolder + GitObjects + GitRefs + GitRepo,
    W: Fn(&str, &[u8]),
{
    for (hook, code, output) in [("pre-commit", 3, "pre out\n"), ("commit-msg", 5, "msg out\n")] {
        let (g, _keep, _write) = make();
        let parent = checkout(&g);
        let t = tree(&g, &[("a", b"next\n")]);
        refuse(&g, hook, code, output);
        assert_eq!(
            g.commit_with_hooks(&t, &[parent], "hooked\n", None, None),
            Ok(HookedCommitOutcome::Refused(HookedCommitRefusal { hook, code, output: output.into() })),
            "{hook}",
        );
    }
}
