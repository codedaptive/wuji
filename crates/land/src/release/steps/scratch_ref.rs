use super::SCRATCH_PREFIX;

pub(crate) fn scratch_ref(op_id: &str, remote: &str, branch: &str) -> String {
    format!("{SCRATCH_PREFIX}{op_id}/{remote}/{branch}")
}
