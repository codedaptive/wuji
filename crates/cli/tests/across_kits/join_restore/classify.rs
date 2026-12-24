// codechi:test rit
use super::support::Fixture;
use gitio::GitError;
use join::JoinAnswer;
use wuji_types::JoinRunError;

#[test]
fn rit_b_a_real_tree_comes_back_as_a_git_error_through_first_resolve() {
    let f = Fixture::new();
    f.state(r#"["vendor/lib"]"#, r#"["vendor/lib"]"#, false);
    let before = f.snapshot();
    let expected = format!(
        "{:?}",
        Err::<JoinAnswer, _>(JoinRunError::Git(GitError {
            args: Vec::new(),
            code: None,
            stderr: r#"not a blob: "vendor/lib" is a "tree""#.into(),
        }))
    );
    assert_eq!(format!("{:?}", f.resolve_here()), expected);
    f.unchanged(&before);
    #[cfg(unix)]
    {
        assert_eq!(f.answer_in_shim(), expected);
        assert_eq!(f.trace(), "ls-tree\n");
        f.unchanged(&before);
    }
}
