// codechi:test zut
use crate::sparse_normalize::sparse_normalize;

#[test]
fn sparse_normalize_rows() {
    let slash = "fatal: specify directories rather than patterns (no leading slash)";
    let glob = "fatal: specify directories rather than patterns.  If your directory really has any of '*?[]\\' in it, \
        pass --skip-checks";
    for (paths, expected) in [
        (&["b", "a//b"][..], Ok(&["a/b", "b"][..])),
        (&["b", "./a"], Ok(&["a", "b"])),
        (&["b", "a/.."], Ok(&["b"])),
        (&["a/", "a//", "a///b//", "a/./b"], Ok(&["a"])),
        (&["a/b/../c", "a/../c"], Ok(&["a/c", "c"])),
        (&["a/b/../..", ".", "./"], Ok(&[])),
        (&["./a/b", "z", "z"], Ok(&["a/b", "z"])),
        (&["b", "a/."], Ok(&["a/", "b"])),
        (&["b", "a/b/.."], Ok(&["a/", "b"])),
        (&["b", "a/b/./"], Ok(&["a/b/", "b"])),
        (&["b", "b/q", "b//q", "b/../b/q"], Ok(&["b"])),
        (&[" a", "a ", "\ta"], Ok(&["a"])),
        (&["a/b c", "a\\b"], Ok(&["a/b c", "a\\b"])),
        (&["b", "../a"], Err("fatal: could not normalize path ../a")),
        (&[".."], Err("fatal: could not normalize path ..")),
        (&["a/b/../../.."], Err("fatal: could not normalize path a/b/../../..")),
        (&["../a", "/a"], Err(slash)),
        (&["//a"], Err(slash)),
        (&["/"], Err(slash)),
        (&["!a"], Err("fatal: specify directories rather than patterns.  If your directory starts with a '!', pass \
            --skip-checks")),
        (&["a*b"], Err(glob)),
        (&["a?b"], Err(glob)),
        (&["a[b]"], Err(glob)),
    ] {
        let paths: Vec<String> = paths.iter().map(|path| path.to_string()).collect();
        let expected = expected.map(|list| list.iter().map(|path| path.to_string()).collect::<Vec<_>>())
            .map_err(String::from);
        assert_eq!(sparse_normalize(&[], &paths, &|_| false), expected, "{paths:?}");
    }
    for (paths, expected) in [
        (&["d/f"][..], Err("fatal: 'd/f' is not a directory; to treat it as a directory anyway, rerun with --skip-checks")),
        (&["./f"][..], Ok(&["f"][..])),
        (&["f/"][..], Ok(&["f"][..])),
        (&["/f"][..], Err(slash)),
        (&["f", ".."], Err("fatal: 'f' is not a directory; to treat it as a directory anyway, rerun with --skip-checks")),
    ] {
        let paths: Vec<String> = paths.iter().map(|path| path.to_string()).collect();
        let expected = expected.map(|list| list.iter().map(|path| path.to_string()).collect::<Vec<_>>())
            .map_err(String::from);
        assert_eq!(sparse_normalize(&[], &paths, &|path| path == "f" || path == "d/f"), expected, "{paths:?}");
    }
}
