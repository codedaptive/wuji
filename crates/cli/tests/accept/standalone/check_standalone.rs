use std::path::Path;

use super::{case_attached_parent::case_attached_parent, case_either_order::case_either_order, case_facts_only::case_facts_only,
    case_immediate_parent::case_immediate_parent, case_push::case_push, case_sparse::case_sparse, case_titles::case_titles, ref_snapshot, State};
use crate::report::Checks;
use crate::stage::{harness_ccwuji, read_reply, setup_step};
use crate::world::{executable, World};

pub fn check_standalone(world: &World, checks: &mut Checks) {
    let (made, saw) = match world.git_ok(&world.work, &["ls-files"]) {
        Ok(files) => {
            let count = files.lines().filter(|line| !line.is_empty()).count();
            (count == 200, format!("{count} tracked files"))
        }
        Err(error) => (false, error),
    };
    checks.check("made the standalone repository", made, &saw);
    let entries: Vec<_> = std::env::split_paths(&world.path).collect();
    let on_path = |name: &str| entries.iter().any(|entry| executable(entry, name));
    let path_ok = on_path("git") && ["dan", "ccting", "ccjin", "mootx01"].iter().all(|name| !on_path(name));
    checks.check("PATH holds git and none of the four tools", path_ok, if path_ok { "held" } else { "PATH did not hold" });
    let initial = ref_snapshot(world, &world.work).ok().and_then(|refs| refs.get("refs/heads/grand").cloned());
    let init = harness_ccwuji(world, &["init"]);
    let _ = setup_step(checks, "ccwuji init --actor accept", &init, "written");
    let mut state = State { world, work: world.work.clone(), replies: Vec::new() };
    let first = case_sparse(&mut state);
    record(checks, world, &world.work, &initial, 1, first);
    let root = &world.root;
    let folders = root.join("a").is_dir() && root.join("b").is_dir();
    let a_first = if folders { case_either_order(&mut state, "a") } else { Err("not made: case 1's folders are missing".to_string()) };
    let tree = a_first.as_ref().ok().cloned();
    record(checks, world, &world.work, &initial, 2, a_first);
    let work3 = root.join("case3/work");
    let made = world.standalone_repository(&work3).map_err(|error| format!("fresh repository not made: {error}")).and_then(|()| {
        let reply = read_reply(&world.ccwuji(&work3, &["init", "--actor", "accept", "--json"]));
        if reply.is(0, "written") { Ok(()) } else { Err(format!("fresh repository: ccwuji init --actor accept: {}", reply.saw)) }
    });
    let third = match made {
        Err(error) => Err(error),
        Ok(()) => {
            let mut fresh = State { world, work: work3.clone(), replies: Vec::new() };
            let result = case_sparse(&mut fresh).and_then(|_| case_either_order(&mut fresh, "b"));
            state.replies.extend(fresh.replies);
            result.and_then(|actual| match &tree {
                None => Err("not made: case 2 did not finish; trees cannot be compared".to_string()),
                Some(expected) if *expected != actual => Err(format!("main trees differ: {expected} and {actual}")),
                Some(_) => Ok(format!("both orders yield tree {actual}")),
            })
        }
    };
    record(checks, world, &world.work, &initial, 3, third);
    let fourth = if folders { case_immediate_parent(&mut state) } else { Err("not made: case 1's folders are missing".to_string()) };
    record(checks, world, &world.work, &initial, 4, fourth);
    let fifth = if folders { case_attached_parent(&mut state) } else { Err("not made: case 1's folders are missing".to_string()) };
    record(checks, world, &world.work, &initial, 5, fifth);
    let sixth = case_push(&mut state);
    record(checks, world, &world.work, &initial, 6, sixth);
    let seventh = case_facts_only(&state.replies);
    record(checks, world, &world.work, &initial, 7, seventh);
}

fn record(checks: &mut Checks, world: &World, work: &Path, initial: &Option<String>, n: u8, result: Result<String, String>) {
    let current = ref_snapshot(world, work).ok().and_then(|refs| refs.get("refs/heads/grand").cloned());
    let result = result.and_then(|saw| {
        if initial.is_none() || current != *initial { Err("grand moved or could not be read".to_string()) } else { Ok(saw) }
    });
    let title = case_titles().into_iter().find(|(number, _)| *number == n).map(|(_, title)| title).unwrap_or("");
    checks.check(&format!("case {n}: {title}"), result.is_ok(), result.as_ref().map_or_else(String::as_str, String::as_str));
}
