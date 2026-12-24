// codechi:test zut
use super::NotFullRefName;

#[test]
fn check_full_ref_name() {
    for (name, expected) in [
        ("refs/heads/main", Ok(())),
        ("refs/", Ok(())),
        ("heads/main", Err(NotFullRefName)),
        ("", Err(NotFullRefName)),
        ("ref/x", Err(NotFullRefName)),
        ("Refs/x", Err(NotFullRefName)),
        (" refs/x", Err(NotFullRefName)),
        ("refsheads/main", Err(NotFullRefName)),
        ("refs", Err(NotFullRefName)),
    ] {
        assert_eq!(super::check_full_ref_name(name), expected, "{name:?}");
    }
}
