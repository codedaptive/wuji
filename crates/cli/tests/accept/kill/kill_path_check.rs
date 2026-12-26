use std::path::Path;

use crate::report::Checks;
use crate::stage::git_out;
use crate::world::{Crash, World};

pub(super) const UPDATE_REF: &str = "git -C \"$0\" update-ref refs/heads/accept-kill HEAD; exit $?";

pub fn kill_path_check(world: &World, checks: &mut Checks) {
    for (crash, want) in [(Crash::Before, ""), (Crash::After, world.base.as_str())] {
        check_kill(world, checks, crash, want);
    }
    world.git(&world.work, &["update-ref", "-d", "refs/heads/accept-kill"]);
}

fn check_kill(world: &World, checks: &mut Checks, crash: Crash, want: &str) {
    let did = format!("killed sh at update-ref, {}", crash.as_str());
    let work = world.work.to_string_lossy();
    match world.killed(&world.work, Path::new("sh"), &["-c", UPDATE_REF, &work], crash) {
        Err(error) => {
            checks.check(&did, false, &format!("the kill path failed: {error}"));
        }
        Ok(ran) => {
            let at = git_out(world, &world.work, &["rev-parse", "-q", "--verify", "refs/heads/accept-kill"]);
            let shown = if at.is_empty() { "absent" } else { at.as_str() };
            checks.check(&did, ran.signal == Some(9) && at == want, &format!("{}; accept-kill {shown}", ran.seen()));
        }
    }
}
