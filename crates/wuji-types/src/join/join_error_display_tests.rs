// codechi:test zut
use crate::{GitError, JoinError, Oid};

const ID: &str = "1111111111111111111111111111111111111111";

fn id() -> Oid {
    Oid::parse(ID).unwrap()
}

#[test]
fn git_shows_args_code_and_stderr() {
    let error = GitError {
        args: vec!["merge-tree".to_string(), "--write-tree".to_string()],
        code: Some(128),
        stderr: "fatal: bad object\n".to_string(),
    };
    assert_eq!(JoinError::Git(error).to_string(), "git merge-tree --write-tree: exit code 128: fatal: bad object");
}

#[test]
fn onto_missing_says_attributes_cannot_be_read() {
    assert_eq!(
        JoinError::OntoMissing(id()).to_string(),
        "onto commit 1111111111111111111111111111111111111111 does not exist, so merge attributes cannot be read \
         from it"
    );
}

#[test]
fn tip_missing_names_the_tip() {
    for (tip, expected) in [
        ("refs/heads/topic", "tip refs/heads/topic does not exist"),
        (ID, "tip 1111111111111111111111111111111111111111 does not exist"),
    ] {
        assert_eq!(JoinError::TipMissing(tip.to_string()).to_string(), expected, "tip={tip}");
    }
}

#[test]
fn merge_commit_says_one_parent_only() {
    assert_eq!(
        JoinError::MergeCommit(id()).to_string(),
        "commit 1111111111111111111111111111111111111111 is a merge commit; replay takes one-parent commits only"
    );
}

#[test]
fn root_commit_says_one_parent_only() {
    assert_eq!(
        JoinError::RootCommit(id()).to_string(),
        "commit 1111111111111111111111111111111111111111 is a root commit; replay takes one-parent commits only"
    );
}

#[test]
fn tip_not_replayed_names_the_ref() {
    assert_eq!(
        JoinError::TipNotReplayed("refs/heads/topic".to_string()).to_string(),
        "git replay gave no update for the tip ref refs/heads/topic"
    );
}

#[test]
fn paused_off_line_names_the_short_id_and_says_not_replayed() {
    let error = JoinError::PausedOffLine {
        paused: Oid::parse("123456789abcdef0123456789abcdef012345678").unwrap(),
        tip: Oid::parse("fedcba9876543210fedcba9876543210fedcba98").unwrap(),
    };
    let text = error.to_string();
    assert_eq!(
        text,
        "123456789abc is a partner's commit a bridge merge keeps, so its resolution is not replayed"
    );
    assert!(!text.contains("fedcba987654"));
}

#[test]
fn empty_author_date_names_the_commit_and_says_why() {
    assert_eq!(
        JoinError::EmptyAuthorDate(id()).to_string(),
        "commit 1111111111111111111111111111111111111111 has an empty author date; commit_tree cannot hand an empty \
         date back unchanged"
    );
}
