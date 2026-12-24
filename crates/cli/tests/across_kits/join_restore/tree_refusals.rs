// codechi:test rit
use super::support::Fixture;
use join::JoinAnswer;
use std::path::PathBuf;
use wuji_types::JoinRunError;

#[test]
fn rit_a_an_overlap_outside_current_files_names_the_all_files_path() {
    let f = Fixture::new();
    f.state(r#"["src/a.rs"]"#, r#"["lib","lib/x","src/a.rs"]"#, true);
    let before = f.snapshot();
    let expected = JoinRunError::ConflictedPathRefused {
        path: Some(PathBuf::from("lib")),
        reason: "not usable paths (one is a folder holding the other): \"lib\" and \"lib/x\""
            .into(),
    };
    refused_here(&f, &expected, &before);
    #[cfg(unix)]
    {
        f.resolve_in_shim(&expected);
        assert_eq!(
            f.trace(),
            "ls-tree\nread-tree\nupdate-index\nwrite-tree\ncommit-tree\n"
        );
        f.unchanged(&before);
    }
}

#[test]
fn rit_a_an_empty_unusable_path_is_refused_naming_it_through_resolve() {
    let f = Fixture::new();
    f.state(r#"[""]"#, r#"[""]"#, true);
    let before = f.snapshot();
    let expected = JoinRunError::ConflictedPathRefused {
        path: Some(PathBuf::from("")),
        reason: "not a usable path (empty): \"\"".into(),
    };
    refused_here(&f, &expected, &before);
    #[cfg(unix)]
    {
        f.resolve_in_shim(&expected);
        assert_eq!(f.trace(), "", "refuse before listing or building any tree");
        f.unchanged(&before);
    }
}

#[test]
fn rit_b_an_overlap_names_the_first_of_its_paths_in_files_order_with_its_reason() {
    refused_before_tree_work(
        r#"["src/a.rs","my 'odd' file.txt","lib","lib/x"]"#,
        "lib",
        "not usable paths (one is a folder holding the other): \"lib\" and \"lib/x\"",
    );
}

#[test]
fn rit_b_an_overlap_takes_the_inner_path_when_it_comes_first_in_files() {
    refused_before_tree_work(
        r#"["lib/x","lib"]"#,
        "lib/x",
        "not usable paths (one is a folder holding the other): \"lib\" and \"lib/x\"",
    );
}

#[test]
fn rit_b_a_dotdot_path_not_as_stored_is_refused_naming_it_with_its_reason() {
    refused_before_tree_work(
        r#"["ok.txt","a/../b"]"#, "a/../b",
        "not a usable path (not as git stores it: a leading '/', or an empty, '.' or '..' part): \"a/../b\"",
    );
}

#[test]
fn rit_b_a_trailing_slash_path_is_refused_naming_it_with_its_reason() {
    refused_before_tree_work(
        r#"["dir/"]"#,
        "dir/",
        "not a usable path (ends in '/', naming a folder's children): \"dir/\"",
    );
}

fn refused_before_tree_work(files: &str, path: &str, reason: &str) {
    let f = Fixture::new();
    f.state(files, files, true);
    let before = f.snapshot();
    let expected = JoinRunError::ConflictedPathRefused {
        path: Some(PathBuf::from(path)),
        reason: reason.into(),
    };
    refused_here(&f, &expected, &before);
    #[cfg(unix)]
    {
        f.resolve_in_shim(&expected);
        assert_eq!(
            f.trace(),
            "",
            "refuse before listing/building a tree or attempting a ref move"
        );
        f.unchanged(&before);
    }
}

fn refused_here(f: &Fixture, expected: &JoinRunError, before: &[Vec<u8>]) {
    assert_eq!(
        format!("{:?}", f.resolve_here()),
        format!("{:?}", Err::<JoinAnswer, _>(expected))
    );
    f.unchanged(before);
}
