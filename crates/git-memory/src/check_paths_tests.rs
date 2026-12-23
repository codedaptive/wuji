// codechi:test zut
use crate::check_paths::check_paths;
use wuji_types::GitError;

#[test]
fn check_paths_names_the_first_invalid_path() {
    let list = |paths: &[&str]| paths.iter().map(|path| path.to_string()).collect::<Vec<_>>();
    for (paths, expected) in [
        (list(&[]), Ok(())),
        (list(&["a", "b/c"]), Ok(())),
        (list(&["a", ""]), Err("invalid path: ")),
        (list(&["a/..", "a//b"]), Err("invalid path: a/..")),
        (list(&["ok", "a//b"]), Err("invalid path: a//b")),
        (list(&["./a"]), Err("invalid path: ./a")),
    ] {
        assert_eq!(check_paths(&paths), expected.map_err(|text| GitError::refusal(vec![], text)), "{paths:?}");
    }
}
