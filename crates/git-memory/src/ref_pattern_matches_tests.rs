// codechi:test zut
use crate::ref_pattern_matches::ref_pattern_matches;

#[test]
fn ref_pattern_matches_rows() {
    for (pattern, refname, expected) in [
        ("refs/wuji/evidence/abc/*", "refs/wuji/evidence/abc/s/x", true),
        ("refs/wuji/evidence/abc/*", "refs/wuji/evidence/abc/r", true),
        ("refs/wuji/evidence/abc/*", "refs/wuji/evidence/abcx/r", false),
        ("refs/heads/ma?n", "refs/heads/main", true),
        ("refs/heads/ma?n", "refs/heads/man", false),
        ("refs/heads/[lm]ain", "refs/heads/main", true),
        ("refs/heads/[lm]ain", "refs/heads/pain", false),
        ("refs/heads/[!m]ain", "refs/heads/main", false),
        ("refs/heads/[!m]ain", "refs/heads/pain", true),
        ("refs/heads/[a-m]ain", "refs/heads/main", true),
        ("refs/*/main", "refs/heads/main", true),
        ("refs/*/main", "refs/remotes/origin/main", true),
        ("main", "refs/heads/main", true),
        ("heads/main", "refs/heads/main", true),
        ("refs/heads/main", "refs/heads/main", true),
        ("HEAD", "HEAD", true),
        ("ain", "refs/heads/main", false),
        ("refs/heads/main/x", "refs/heads/main", false),
    ] {
        assert_eq!(ref_pattern_matches(pattern, refname), expected, "{pattern} against {refname}");
    }
}
