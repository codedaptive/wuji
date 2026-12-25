// codechi:test rit
use crate::{json, moot::{config, Moot}, support::{write, Fixture}};
use wuji_api::GitRepo;

#[test]
fn conflicted_join_writes_one_conflict_record() {
    let f = Fixture::new(); config(&f, "--moot"); let moot = Moot::new("ok");
    f.save_topic(); f.advance_zone(true);
    json::check(moot.run(&f, &f.request, &["--json", "join"], "", "positive"), "join", 1, "conflicted");
    let record = moot.one("positive", "conflict", "join", 1);
    for field in ["src/file", "\"zone\":\"core\"", "\"request\":\"task\""] { assert!(record.contains(field), "{record}"); }
}

fn agent_usage_refusal(args: &[&str], unset_mode: bool) {
    let f = Fixture::new(); config(&f, "--moot"); let moot = Moot::new("ok");
    assert!(f.request.join(".git").is_file());
    let mut command = moot.command(&f, &f.request, args, "", "positive");
    if unset_mode { command.env_remove("CCWUJI_MOOT"); }
    let out = command.output().unwrap();
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    let record = moot.one("positive", "refusal", "join", 2);
    let field = record.split_once("\"repo\":\"").expect("repo is a JSON string").1;
    let (repo, _) = wuji_types::parse_json_string(field, 0).unwrap();
    assert_eq!(std::fs::canonicalize(repo).unwrap(), std::fs::canonicalize(&f.common).unwrap());
}

macro_rules! agent_usage_case {
    ($name:ident, $unset:literal, $($arg:literal),+) => {
        #[test]
        fn $name() { agent_usage_refusal(&[$($arg),+], $unset); }
    };
}
agent_usage_case!(agent_usage_refusal_writes_one_refusal_record, false, "--json", "join", "extra-arg");
agent_usage_case!(config_only_worktree_usage_refusal_names_common_dir, true, "--json", "join", "--actor", "x");

#[test]
fn undo_writes_one_undo_record() {
    let f = Fixture::new(); config(&f, "--moot"); let moot = Moot::new("ok");
    f.save_topic(); f.advance_zone(false);
    json::check(f.app(&["--json", "join"]), "join", 0, "rebased");
    json::check(moot.run(&f, &f.request, &["--json", "undo"], "", "positive"), "undo", 0, "undone");
    let record = moot.one("positive", "undo", "undo", 0);
    for field in ["\"zone\":\"core\"", "\"request\":\"task\""] { assert!(record.contains(field), "{record}"); }
}

#[test]
fn collision_writes_overlapping_paths() {
    let f = Fixture::new(); config(&f, "--moot"); let moot = Moot::new("ok");
    let peer = f.root.join("peer");
    let out = f.command(f.git.repo(), &["--json", "--actor", "test", "folder", "request", "core", "peer", peer.to_str().unwrap(), "--paths", "src", "sub"]).output().unwrap();
    json::check(out, "folder", 0, "made");
    for (path, bytes) in [(&f.request, b"task\n".as_slice()), (&peer, b"peer\n".as_slice())] {
        write(path, "src/file", bytes);
        json::check(f.command(path, &["--json", "save", "Save changes"]).output().unwrap(), "save", 0, "saved");
    }
    json::check(moot.run(&f, f.git.repo(), &["--json", "--actor", "test", "overlap", "core"], "", "positive"), "overlap", 0, "overlaps");
    let record = moot.one("positive", "collision", "overlap", 0);
    assert!(record.contains("\"paths\":[\"src/file\"]"), "{record}");
}
