// codechi:test zut
use super::kill_path_check::UPDATE_REF;

#[test]
fn sh_stays_the_parent_of_the_git_it_runs() {
    assert!(UPDATE_REF.ends_with("; exit $?"), "sh would exec git: {UPDATE_REF}");
}
