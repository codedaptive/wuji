//! read_guard_packs: what guard_decide_with_packs needs read with git for a hook run. It runs git, so it has no unit
//! test; tests/guard_zit/pack.rs covers it: a real pack-refs transaction's prepared runs, a create that does not
//! resolve to its new value and a delete that packed-refs does not hold at its old value.

use gitio::{Git, GitError};

use super::hook_lines::hook_lines;
use super::hook_value::HookValue;
use super::is_zero::is_zero;
use super::packed_ref::packed_ref;
use super::{GuardHook, RefFacts};
use crate::LandRefs;

/// One RefFacts per distinct refname, in first-appearance order, that a reference-transaction in state `prepared`
/// creates or deletes (both sides plain oids, exactly one all-zero) on `refs/heads/<origin_branch>`,
/// `refs/heads/<integration_branch>` or under `refs/wuji/evidence/`. Every other hook or state gives none, and git is
/// not run. `packed` comes from `<common dir>/packed-refs`, read once and only when some line creates or deletes
/// such a ref; a failed read, absent or not, gives None, so a delete that needs it is refused. read_ref's and
/// common_dir's errors come back.
pub fn read_guard_packs(
    git: &Git,
    hook: &GuardHook,
    input: &str,
    refs: &LandRefs,
) -> Result<Vec<RefFacts>, GitError> {
    if !matches!(hook, GuardHook::ReferenceTransaction { state } if state == "prepared") {
        return Ok(Vec::new());
    }
    let origin = format!("refs/heads/{}", refs.origin_branch);
    let integration = format!("refs/heads/{}", refs.integration_branch);
    let mut names: Vec<&str> = Vec::new();
    for line in hook_lines(hook, input, refs) {
        let guarded = line.refname == origin
            || line.refname == integration
            || line.refname.starts_with("refs/wuji/evidence/");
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
