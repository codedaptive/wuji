// codechi:test zut
//! check_need_paths: clean paths deduplicated after cleaning in the order given, each refused path listed once
//! as given with its reason, an empty list giving both lists empty.

use super::check_need_paths;

#[test]
fn check_need_paths_cleans_dedupes_and_refuses_each() {
    type Row<'a> = (&'a [&'a str], &'a [&'a str], &'a [(&'a str, &'a [&'a str])]);
    let rows: [Row; 9] = [
        (&["a", "b/c", "d/"], &["a", "b/c", "d"], &[]),
        (&["."], &[], &[(".", &["the whole tree"])]),
        (&["./"], &[], &[("./", &["the whole tree", "\"./\""])]),
        (&["../x"], &[], &[("../x", &["\"../x\""])]),
        (&["a\nb"], &[], &[("a\nb", &["line break"])]),
        (&["b", "a/", "a"], &["b", "a"], &[]),
        (&["../x", "../x"], &[], &[("../x", &["\"../x\""])]),
        (&["../x", "a", ".", "b", "a/"], &["a", "b"], &[("../x", &["\"../x\""]), (".", &["the whole tree"])]),
        (&[], &[], &[]),
    ];
    for (given, clean, refused) in rows {
        let paths: Vec<String> = given.iter().map(|p| p.to_string()).collect();
        let got = check_need_paths(&paths);
        assert_eq!(got.clean, clean, "{given:?}: clean");
        let got_paths: Vec<&str> = got.refused.iter().map(|(path, _)| path.as_str()).collect();
        let want_paths: Vec<&str> = refused.iter().map(|(path, _)| *path).collect();
        assert_eq!(got_paths, want_paths, "{given:?}: refused paths");
        for ((path, err), (_, parts)) in got.refused.iter().zip(refused) {
            for part in *parts {
                assert!(err.reason.contains(part), "{given:?}: {path:?} reason {:?} lacks {part:?}", err.reason);
            }
        }
    }
}
