use std::collections::BTreeMap;
use std::path::Path;
use crate::world::World;
use crate::stage::git_out;
use super::keeps_ref::keeps_ref;

pub fn ref_snapshot(world: &World, work: &Path) -> Result<BTreeMap<String, String>, String> {
    let output = git_out(world, work, &["for-each-ref", "--format=%(refname) %(objectname)"]);
    if output.is_empty() { return Err("cannot read refs".to_string()); }
    output.lines().filter(|line| keeps_ref(line)).map(|line| {
        let (name, id) = line.split_once(' ').ok_or_else(|| format!("bad ref: {line}"))?;
        Ok((name.to_string(), id.to_string()))
    }).collect()
}
