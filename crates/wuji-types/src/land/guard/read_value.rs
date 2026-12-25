use crate::Oid;

use super::hook_value::HookValue;

pub(crate) fn read_value(field: &str) -> Option<HookValue> {
    match field.strip_prefix("ref:") {
        Some(target) => (!target.is_empty()).then_some(HookValue::Symbolic),
        None => Oid::parse(field).ok().map(HookValue::Oid),
    }
}
