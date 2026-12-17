// codechi:test rit
//! Missing integration is refused without changing repository state.
use super::fixture::Landing;
use crate::{json::read, support::raw};

#[test]
fn land_publish_and_publish_hotfix_refuse_when_the_integration_branch_is_missing() {
    let mut failed = Vec::new();
    for (verb, takes_commit) in [("land", true), ("publish", false), ("publish-hotfix", true)] {
        let result = std::panic::catch_unwind(|| {
            let s = Landing::new(false);
            raw(&s.f.git, &["update-ref", "-d", "refs/heads/integration"]);
            let before = s.observe();
            let word = takes_commit.then_some(s.squash.commit.as_str());
            let output = s.output(verb, word);
            assert_eq!(output.status.code(), Some(3), "{verb}: {output:?}");
            let r = read(output, verb, 3);
            assert_eq!(r.text("outcome"), "refused", "{verb}");
            assert_eq!(r.strings("lines")[0], "refs/heads/integration does not exist; nothing was written and no ref moved", "{verb}");
            assert_eq!(r.text("owner"), "the repository's branches", "{verb}");
            assert_eq!(r.text("next"), "create refs/heads/integration, then repeat the same command", "{verb}");
            assert_eq!(s.observe(), before, "{verb}");
        });
        if result.is_err() { failed.push(verb); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
