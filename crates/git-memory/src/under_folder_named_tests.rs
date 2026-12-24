// codechi:test zut

#[test]
fn under_folder_named() {
    use crate::under_folder_named::under_folder_named;
    for (names, path, expected) in [
        (vec!["build/out"], "a/build/out/x", true),
        (vec!["build/out"], "build/out/x", true),
        (vec!["build/out"], "a/build/outer/x", false),
        (vec!["build/out"], "build/out", false),
        (vec!["build/out"], "a/build/out/", true),
        (vec!["out"], "xout/y", false),
        (vec!["other", "build/out"], "a/build/out/x", true),
        (vec![], "a/build/out/x", false),
    ] {
        let names = names.iter().map(|name| (*name).to_string()).collect::<Vec<_>>();
        assert_eq!(under_folder_named(&names, path), expected, "{names:?}, {path}");
    }
}
