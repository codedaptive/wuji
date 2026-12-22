// codechi:test zut
use land::LandRefs;

use super::check_protect_names;

#[test]
fn checks_full_ref_names_and_refuses_the_first_invalid_or_held_branch() {
    let refs = LandRefs { origin_branch: "main".into(), integration_branch: "dev".into(), remote: "origin".into() };
    let rows = [
        (vec!["release/v1"], Ok(())),
        (
            vec!["release/v1", "bad name", "dev"],
            Err("--protect \"bad name\" does not make a well-formed refs/heads/<name> ref name".to_string()),
        ),
        (vec!["main"], Err("main is the origin branch, which the guard holds already".into())),
        (vec!["dev"], Err("dev is the integration branch, which the guard holds already".into())),
    ];
    for (names, expected) in rows {
        let names: Vec<String> = names.into_iter().map(String::from).collect();
        let result = check_protect_names(&names, &refs, |r| {
            matches!(r, "refs/heads/release/v1" | "refs/heads/main" | "refs/heads/dev")
        });
        assert_eq!(result, expected, "{names:?}");
    }
}
