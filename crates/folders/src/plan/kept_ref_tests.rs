// codechi:test zut

use super::{kept_ref, KeptOwner};

fn checkout(branch: &str) -> KeptOwner {
    KeptOwner::Checkout { branch: branch.to_string() }
}

#[test]
fn kept_ref_names_each_owner_or_refuses() {
    let request = KeptOwner::Request { zone: "folders".to_string(), request: "r1".to_string() };
    let zone = KeptOwner::Zone { zone: "red".to_string() };
    let rows: [(&str, KeptOwner, &str, Result<&str, &str>); 6] = [
        ("request", request, "branch", Ok("refs/wuji/dropped/folders/r1/op-7/branch")),
        ("zone", zone, "branch", Ok("refs/wuji/dropped/zone/red/op-7/branch")),
        ("checkout", checkout("refs/heads/fix-a"), "branch", Ok("refs/wuji/kept/fix-a/op-7/branch")),
        (
            "checkout name with a slash",
            checkout("refs/heads/fix/a"),
            "snapshot",
            Ok("refs/wuji/kept/fix/a/op-7/snapshot"),
        ),
        (
            "checkout on a tag",
            checkout("refs/tags/x"),
            "branch",
            Err("the checkout branch refs/tags/x is not a refs/heads/ branch"),
        ),
        (
            "checkout with no name",
            checkout("refs/heads/"),
            "branch",
            Err("the checkout branch refs/heads/ is not a refs/heads/ branch"),
        ),
    ];
    for (case, owner, leaf, expected) in rows {
        let got = kept_ref(&owner, "op-7", leaf).map_err(|err| err.reason);
        assert_eq!(got.as_deref().map_err(String::as_str), expected, "{case}");
    }
}
