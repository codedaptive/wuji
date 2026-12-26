use super::{
    kill_join_after, kill_join_before, kill_land, kill_not_run, kill_path_check, kill_publish, kill_setup, squash_ready,
};
use crate::report::Checks;
use crate::stage::harness_ccwuji;
use crate::world::{Crash, World};

pub fn run_kill(world: &World, checks: &mut Checks) {
    kill_path_check(world, checks);
    let state = match kill_setup(world, checks) {
        Ok(state) => state,
        Err(why) => return kill_not_run(checks, 0, &why),
    };
    if !kill_join_before(world, checks, &state) {
        return kill_not_run(checks, 1, "case 1's join did not move zone a, so nothing can rebase r2");
    }
    kill_join_after(world, checks, &state);
    let first = match squash_ready(world, checks, "a") {
        Ok(commit) => commit,
        Err(why) => return kill_not_run(checks, 2, &why),
    };
    if !kill_land(world, checks, &state, 2, &first, Crash::Before) {
        return kill_not_run(checks, 3, "case 3's first landing did not land");
    }
    let publish = harness_ccwuji(world, &["publish"]);
    if !checks.check("set-up: ccwuji publish --actor accept (the first landing)", publish.is(0, "published"), &publish.saw) {
        return kill_not_run(checks, 3, "the first landing was not published, so integration is not free");
    }
    let second = match squash_ready(world, checks, "b") {
        Ok(commit) => commit,
        Err(why) => return kill_not_run(checks, 3, &why),
    };
    if !kill_land(world, checks, &state, 3, &second, Crash::After) {
        return kill_not_run(checks, 4, "case 3's second landing did not land, so there is nothing to publish");
    }
    kill_publish(world, checks, &state, &second);
}
