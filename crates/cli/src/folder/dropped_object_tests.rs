// codechi:test zut
use super::dropped_object;
use verbs::report::OutValue::{Null, Object, Text};

#[test]
fn dropped_object_names_the_first_root_and_each_kept_leaf() {
    let root = "refs/wuji/dropped/core/task/op-1";
    let branch = "refs/wuji/dropped/core/task/op-1/branch";
    let snapshot = "refs/wuji/dropped/core/task/op-2/snapshot";
    for (b, s, expected_root, branch_value, snapshot_value) in [
        (Some(branch), None, root, Text(branch.into()), Null),
        (None, Some(snapshot), "refs/wuji/dropped/core/task/op-2", Null, Text(snapshot.into())),
        (Some(branch), Some(snapshot), root, Text(branch.into()), Text(snapshot.into())),
        (None, None, "", Null, Null),
    ] {
        let (actual_root, object) = dropped_object(b, s);
        assert_eq!(actual_root, expected_root, "{b:?} {s:?}");
        assert_eq!(
            object,
            Object(vec![
                ("ref".into(), Text(expected_root.into())),
                ("branch".into(), branch_value),
                ("snapshot".into(), snapshot_value),
            ]),
            "{b:?} {s:?}"
        );
    }
}
