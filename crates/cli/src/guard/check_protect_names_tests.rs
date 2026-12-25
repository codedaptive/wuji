// codechi:test zut
use wuji_types::LandRefs;
use std::cell::Cell;

use super::check_protect_names;

#[test]
fn checks_full_ref_names_and_refuses_the_first_invalid_or_held_branch() {
    let refs = LandRefs { origin_branch: "main".into(), integration_branch: "dev".into(), remote: "origin".into() };
    let error = wuji_types::GitError::refusal(vec![], "ref format check failed");
    let rows = [
        (vec!["release/v1"], Ok(Ok(()))),
        (
            vec!["release/v1", "bad name", "dev"],
            Ok(Err("--protect \"bad name\" does not make a well-formed refs/heads/<name> ref name".to_string())),
        ),
        (vec!["main"], Ok(Err("main is the origin branch, which the guard holds already".into()))),
        (vec!["dev"], Ok(Err("dev is the integration branch, which the guard holds already".into()))),
        (vec!["release/v1", "broken", "main"], Err(error.clone())),
    ];
    for (names, expected) in rows {
        let names: Vec<String> = names.into_iter().map(String::from).collect();
        let failed = Cell::new(false);
        let result = check_protect_names(&names, &refs, |r| {
            assert!(!failed.get(), "checked {r} after git failure for {names:?}");
            if r == "refs/heads/broken" {
                failed.set(true);
                Err(error.clone())
            } else {
                Ok(matches!(r, "refs/heads/release/v1" | "refs/heads/main" | "refs/heads/dev"))
            }
        });
        assert_eq!(result, expected, "{names:?}");
    }
}
