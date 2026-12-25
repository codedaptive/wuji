use crate::stage::git_out;
use crate::world::World;

pub fn remote_git(world: &World, args: &[&str]) -> String {
    let origin = world.origin();
    let origin = origin.to_string_lossy();
    let mut all = vec!["--git-dir", origin.as_ref()];
    all.extend_from_slice(args);
    git_out(world, &world.root, &all)
}
