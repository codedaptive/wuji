//! state_base_after: the base a paused join's request stands on once resolved. state_base_after_tests covers a
//! state with a base and one without.

use crate::join_state::JoinState;
use crate::request_base::RequestBase;

pub(crate) fn state_base_after(state: &JoinState) -> RequestBase {
    state.base.clone().unwrap_or_else(|| RequestBase { base: state.onto.clone(), partners: vec![] })
}
