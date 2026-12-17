// codechi:test zut
//! need_paths: duplicates after cleaning counted once, the order given kept, an empty list refused, and a list
//! with refused paths refused with its first refusal.

use super::need_paths::need_paths;

type Row = (&'static [&'static str], Result<&'static [&'static str], &'static str>);

#[test]
fn need_paths_cleans_dedupes_and_refuses() {
    let rows: [Row; 4] = [
        (&["a", "a/", "b"], Ok(&["a", "b"])),
        (&[], Err("no path")),
        (&["a", "../x", "b"], Err("\"../x\"")),
        (&["../x", "."], Err("\"../x\"")),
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
