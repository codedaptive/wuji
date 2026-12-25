// codechi:test zut
use crate::wildmatch::wildmatch;

#[test]
fn wildmatch_with_pathname() {
    let rows: [(&str, &[u8], bool); 52] = [
        ("*.pem", b"a.pem", true),
        ("*.pem", b"d/a.pem", false),
        ("d/*", b"d/a", true),
        ("d/*", b"d/a/b", false),
        ("a?c", b"abc", true),
        ("a?c", b"a/c", false),
        ("a?c", b"ac", false),
        ("**/.env", b".env", true),
        ("**/.env", b"a/b/.env", true),
        ("**/.env", b"a/.envx", false),
        ("dir/**", b"dir/x", true),
        ("dir/**", b"dir/x/y", true),
        ("dir/**", b"dir", false),
        ("a/**/b", b"a/x/b", true),
        ("a/**/b", b"a/x/y/b", true),
        ("a/**/b", b"a/xb", false),
        ("a**b", b"axyb", true),
        ("a**b", b"ab", true),
        ("[ab].txt", b"a.txt", true),
        ("[ab].txt", b"c.txt", false),
        ("[!ab].txt", b"c.txt", true),
        ("[!ab].txt", b"a.txt", false),
        ("[^ab].txt", b"c.txt", true),
        ("a[!x]b", b"a/b", false),
        ("k[0-9]", b"k7", true),
        ("k[0-9]", b"kx", false),
        ("[[:digit:]]x", b"5x", true),
        ("[[:digit:]]x", b"ax", false),
        ("[[:upper:]]", b"Q", true),
        ("[[:upper:]]", b"q", false),
        ("\\*", b"*", true),
        ("\\*", b"a", false),
        ("a", b"ab", false),
        ("A.pem", b"a.pem", false),
        ("*.pem", b"\xff\xfe.pem", true),
        ("?.pem", b"\xff.pem", true),
        ("x[[:punct:]]", b"x/", false),
        ("[[:alpha:]]", b"q", true),
        ("[[:alnum:]]", b"_", false),
        ("[[:blank:]]", b"\t", true),
        ("[[:blank:]]", b"a", false),
        ("[[:cntrl:]]", b"\x07", true),
        ("[[:cntrl:]]", b"a", false),
        ("[[:graph:]]", b"!", true),
        ("[[:graph:]]", b" ", false),
        ("[[:lower:]]", b"q", true),
        ("[[:lower:]]", b"Q", false),
        ("[[:print:]]", b" ", true),
        ("[[:print:]]", b"\x07", false),
        ("[[:alnum:]]", b"7", true),
        ("[[:space:]]", b"a", false),
        ("[[:xdigit:]]", b"F", true),
    ];
    for (pattern, text, expected) in rows {
        assert_eq!(
            wildmatch(pattern.as_bytes(), text, true),
            expected,
            "pattern {pattern:?}, text {text:?}, pathname true"
        );
    }
    for (name, pattern, expected) in [
        ("double_star_shortcut_needs_pathname", "a/**/b", true),
        ("inner_double_star_crosses_slash_without_pathname", "a**b", false),
    ] {
        assert_eq!(wildmatch(pattern.as_bytes(), b"a/b", true), expected, "{name}, pathname true");
    }
}

#[test]
fn wildmatch_without_pathname() {
    for (pattern, text, expected) in [
        ("*/refs/wuji/evidence/abc/*", "/refs/wuji/evidence/abc/s/x", true),
        ("*/refs/wuji/evidence/abc/*", "/refs/wuji/evidence/abc/r", true),
        ("*/refs/wuji/evidence/abc/*", "/refs/wuji/evidence/abcx/r", false),
        ("*/refs/heads/ma?n", "/refs/heads/main", true),
        ("*/refs/heads/ma?n", "/refs/heads/man", false),
        ("*/refs/heads/[lm]ain", "/refs/heads/main", true),
        ("*/refs/heads/[lm]ain", "/refs/heads/pain", false),
        ("*/refs/heads/[!m]ain", "/refs/heads/main", false),
        ("*/refs/heads/[!m]ain", "/refs/heads/pain", true),
        ("*/refs/heads/[a-m]ain", "/refs/heads/main", true),
        ("*/refs/*/main", "/refs/heads/main", true),
        ("*/refs/*/main", "/refs/remotes/origin/main", true),
        ("*/main", "/refs/heads/main", true),
        ("*/heads/main", "/refs/heads/main", true),
        ("*/refs/heads/main", "/refs/heads/main", true),
        ("*/HEAD", "/HEAD", true),
        ("*/ain", "/refs/heads/main", false),
        ("*/refs/heads/main/x", "/refs/heads/main", false),
        ("*.pem", "d/a.pem", true),
        ("a?c", "a/c", true),
        ("a[!x]b", "a/b", true),
        ("d/*", "d/a/b", true),
        ("**/.env", ".env", false),
        ("dir/**", "dir", false),
        ("[[:alpha:]]", "q", true),
        ("[[:alpha:]]", "5", false),
        ("[[:digit:]]x", "5x", true),
        ("[[:space:]]", " ", true),
        ("[[:xdigit:]]", "g", false),
        ("x[[:punct:]]", "x/", true),
    ] {
        assert_eq!(
            wildmatch(pattern.as_bytes(), text.as_bytes(), false),
            expected,
            "pattern {pattern:?}, text {text:?}, pathname false"
        );
    }
    for (name, pattern, expected) in [
        ("double_star_shortcut_needs_pathname", "a/**/b", false),
        ("inner_double_star_crosses_slash_without_pathname", "a**b", true),
    ] {
        assert_eq!(wildmatch(pattern.as_bytes(), b"a/b", false), expected, "{name}, pathname false");
    }
}
