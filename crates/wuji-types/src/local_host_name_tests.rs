// codechi:test zut
#[test]
fn local_host_name() {
    let cases = [
        ("plain", "plain", "plain"),
        ("local_suffix", "a.local", "a"),
        ("local_suffix_trailing_dot", "a.local.", "a"),
        ("uppercase_suffix", "a.LOCAL", "a"),
        ("empty_name", ".local", ".local"),
        ("multiple_labels", "a.b.local", "a.b.local"),
        ("other_suffix", "a.example", "a.example"),
    ];
    for (name, host, expected) in cases {
        assert_eq!(crate::local_host_name::local_host_name(host), expected, "{name}");
    }
}
