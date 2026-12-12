use gitio::{Git, GitError};

use super::hook_lines::hook_lines;
use super::hook_value::HookValue;
use super::is_zero::is_zero;
use super::packed_ref::packed_ref;
use super::{GuardHook, RefFacts};
use crate::LandRefs;

pub fn read_guard_packs(
    git: &Git,
    hook: &GuardHook,
    input: &str,
    refs: &LandRefs,
    protected: &[String],
) -> Result<Vec<RefFacts>, GitError> {
    if !matches!(hook, GuardHook::ReferenceTransaction { state } if state == "prepared") {
        return Ok(Vec::new());
    }
    let mut names: Vec<&str> = Vec::new();
    for line in hook_lines(hook, input, refs) {
        let guarded = line.refname.starts_with("refs/wuji/evidence/")
            || line.refname.strip_prefix("refs/heads/").is_some_and(|branch| {
                branch == refs.origin_branch || branch == refs.integration_branch || protected.iter().any(|b| b == branch)
            });
        let create_or_delete = match (&line.old, &line.new) {
            (HookValue::Oid(old), HookValue::Oid(new)) => is_zero(old) != is_zero(new),
            _ => false,
        };
        if guarded && create_or_delete && !names.contains(&line.refname) {
            names.push(line.refname);
        }
    }
    if names.is_empty() {
        return Ok(Vec::new());
    }
    let file = std::fs::read(git.common_dir()?.join("packed-refs")).ok();
    names
        .into_iter()
        .map(|refname| {
            Ok(RefFacts {
                refname: refname.to_string(),
                resolved: git.read_ref(refname)?,
                packed: packed_ref(file.as_deref(), refname),
            })
        })
        .collect()
}
