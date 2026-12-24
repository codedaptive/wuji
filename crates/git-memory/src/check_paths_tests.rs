// codechi:test zut
use crate::check_paths::check_paths;
use wuji_types::GitError;

#[test]
fn check_paths_names_the_first_invalid_path() {
    let list = |paths: &[&str]| paths.iter().map(|path| path.to_string()).collect::<Vec<_>>();
    for (paths, expected) in [
        (list(&[]), Ok(())),
        (list(&["a", "b/c"]), Ok(())),
        (list(&["a//b", "./a", "a/..", "a/"]), Ok(())),
        (list(&["a", ""]), Err("not a usable path: \"\"")),
        (list(&["ok", "-x", ""]), Err("not a usable path: \"-x\"")),
        (list(&["a\nb"]), Err("not a usable path: \"a\\nb\"")),
        (list(&["a\rb"]), Err("not a usable path: \"a\\rb\"")),
        (list(&["a\0b"]), Err("not a usable path: \"a\\0b\"")),
    ] {
        assert_eq!(check_paths(&paths), expected.map_err(|text| GitError::refusal(vec![], text)), "{paths:?}");
    }
}
