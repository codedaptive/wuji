//! need_paths: duplicates after cleaning counted once, the order given kept, an empty list and a refused path
//! refused.

use super::need_paths::need_paths;

/// One case: the paths given, and the clean list expected or a fragment of the refusal's reason.
type Row = (&'static [&'static str], Result<&'static [&'static str], &'static str>);

#[test]
fn need_paths_cleans_dedupes_and_refuses() {
    let rows: [Row; 4] = [
        (&["a", "a/", "b"], Ok(&["a", "b"])),
        (&["b", "a"], Ok(&["b", "a"])),
        (&[], Err("no path")),
        (&["a", "../x", "b"], Err("\"../x\"")),
    ];
    for (given, want) in rows {
        let paths: Vec<String> = given.iter().map(|p| p.to_string()).collect();
        match (need_paths(&paths), want) {
            (Ok(got), Ok(want)) => assert_eq!(got, want, "{given:?}"),
            (Err(err), Err(part)) => assert!(err.reason.contains(part), "{given:?}: {}", err.reason),
            (got, want) => panic!("{given:?}: got {got:?}, want {want:?}"),
        }
    }
}
