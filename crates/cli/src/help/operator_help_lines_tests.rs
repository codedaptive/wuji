// codechi:test zut
use super::operator_help_lines;

#[test]
fn the_five_standalone_steps_in_order() {
    assert_eq!(
        operator_help_lines(),
        vec![
            "1. Set up once: ccwuji init --actor <you>. Optionally ccwuji guard install --actor <you>, so only Wuji's own operations move the guarded branches.",
            "2. One sparse checkout per piece of work, each on a new branch from its parent: ccwuji folder new <path> --parent main --branch <name> --paths <path>... --actor <you>. A checkout's own branch can be the parent of another.",
            "3. In each checkout: make the change, ccwuji save \"<what it does>\", then ccwuji join. Checkouts that share files join in either order; one whose parent moved is rebased, then joins.",
            "4. Publish a branch: ccwuji push main --remote <name> --actor <you>. It pushes only forward, under a lease, and reads the remote back.",
            "5. When something goes wrong: a step to take back, ccwuji undo in that checkout; a ref in the wrong place, ccwuji log then ccwuji restore <op id> <ref> --actor <you>; a command killed part way, run it again; another machine's work, ccwuji backup and ccwuji restore-backup <host>.",
        ]
    );
}
