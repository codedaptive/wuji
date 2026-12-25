use super::bad_policy::bad_policy;
use super::parse_line_name::parse_line_name;
use super::render_line_name::render_line_name;
use super::{LineBranch, LineVersion, PolicyRefusal};
use crate::squash::LandRefs;

pub(crate) fn line_branch_refusal(branches: &[LineBranch], base: &str, refs: &LandRefs) -> Option<PolicyRefusal> {
    let name_key = |index: usize| format!("line.branch[{index}].name");
    let placed = |name: &str| name.contains("{major}") && name.contains("{minor}");
    let unplaced = branches.iter().position(|branch| !placed(&branch.name));
    if let Some(index) = unplaced {
        return Some(bad_policy(name_key(index), "must hold {major} and {minor}"));
    }
    let earlier = |index: usize, same: &dyn Fn(&LineBranch, &LineBranch) -> bool| {
        branches[..index].iter().position(|before| same(before, &branches[index]))
    };
    if let Some(index) = (0..branches.len()).find(|&index| earlier(index, &|a, b| a.role == b.role).is_some()) {
        let rule = format!("repeats the role {}", branches[index].role);
        return Some(bad_policy(format!("line.branch[{index}].role"), rule));
    }
    let at = LineVersion { major: 1, minor: 2 };
    let same_name = |a: &LineBranch, b: &LineBranch| render_line_name(&a.name, &at) == render_line_name(&b.name, &at);
    if let Some((index, before)) = (0..branches.len()).find_map(|index| Some((index, earlier(index, &same_name)?))) {
        return Some(bad_policy(name_key(index), format!("gives the same name as {}", name_key(before))));
    }
    let taken = ["main", base, &refs.origin_branch, &refs.integration_branch];
    branches.iter().enumerate().find_map(|(index, branch)| {
        let name = taken.iter().find(|name| parse_line_name(&branch.name, name).is_some())?;
        Some(bad_policy(name_key(index), format!("can give {name}")))
    })
}
