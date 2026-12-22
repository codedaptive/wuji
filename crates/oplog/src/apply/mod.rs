//! Applying an op: the repeat-safe lookup, the ref name check, the intent, the one ref transaction carrying the
//! op label (WUJI_OP naming the op for the guard hook), and its closing record (transact_and_close, the part
//! after the intent, shared with protect's apply_protected_with_step); apply_with_values is the
//! entry point that writes the caller's values in the intent and closing record, apply the one with none; and
//! running work under a held lock, logging the lock's guard removals and takeover first; and opening a remote
//! intent, marked with the remote, with no ref transaction; and the public appenders append_op_record and
//! append_valued_record, each one record under its own take of the lock.
//! Every writer of the log holds the log's own lock `oplog` (hold_oplog) from its first record to its last;
//! The writes made under it (apply_held, transact_and_close, log_moveless_op, the protected step's appends,
//! settle_intent, open_remote_intent and close_intent) append through the unlocked append_marked_record, which
//! takes no lock.

mod append_op_record;
mod append_valued_record;
mod apply;
mod apply_held;
mod apply_outcome;
mod apply_with_values;
mod check_ref_moves;
mod check_ref_names;
mod close_after_update;
mod find_done_in;
mod find_done_record;
mod guard_removal_op;
mod guard_removal_ops;
mod held_lock_error;
mod hold_oplog;
mod lock_request;
mod log_moveless_op;
mod new_op_id;
mod op_id_from_parts;
mod op_label;
mod open_remote_intent;
mod ref_format_verdict;
mod ref_updates;
mod remote_intent_outcome;
mod remote_intent_verdict;
mod takeover_op;
mod transact_and_close;
mod valued_outcome;
mod with_lock;
mod with_lock_notifying;
mod with_lock_waiting;
mod wuji_op_env;

#[cfg(test)]
mod check_ref_moves_tests;
#[cfg(test)]
mod close_after_update_tests;
#[cfg(test)]
mod find_done_in_tests;
#[cfg(test)]
mod find_done_record_tests;
#[cfg(test)]
mod guard_removal_op_tests;
#[cfg(test)]
mod guard_removal_ops_tests;
#[cfg(test)]
mod op_id_from_parts_tests;
#[cfg(test)]
mod op_label_tests;
#[cfg(test)]
mod ref_format_verdict_tests;
#[cfg(test)]
mod ref_updates_tests;
#[cfg(test)]
mod takeover_op_tests;
#[cfg(test)]
mod with_lock_tests;

pub use append_op_record::append_op_record;
pub use append_valued_record::append_valued_record;
pub use apply::apply;
pub use apply_outcome::ApplyOutcome;
pub use apply_with_values::apply_with_values;
pub use find_done_record::find_done_record;
pub use held_lock_error::HeldLockError;
pub use lock_request::LockRequest;
pub use new_op_id::new_op_id;
pub use op_label::op_label;
pub use open_remote_intent::open_remote_intent;
pub use remote_intent_outcome::RemoteIntentOutcome;
pub use takeover_op::takeover_op;
pub use valued_outcome::ValuedOutcome;
pub use with_lock::with_lock;
pub use with_lock_notifying::with_lock_notifying;
pub use with_lock_waiting::with_lock_waiting;
pub use with_lock::JOIN_WAIT_DEFAULT;
pub use wuji_op_env::WUJI_OP_ENV;

pub(crate) use check_ref_moves::check_ref_moves;
pub(crate) use check_ref_names::check_ref_names;
pub(crate) use close_after_update::close_after_update;
pub(crate) use find_done_in::find_done_in;
pub(crate) use guard_removal_op::guard_removal_op;
pub(crate) use hold_oplog::hold_oplog;
pub(crate) use op_id_from_parts::op_id_from_parts;
pub(crate) use ref_format_verdict::ref_format_verdict;
pub(crate) use ref_updates::ref_updates;
pub(crate) use remote_intent_verdict::remote_intent_verdict;
pub(crate) use transact_and_close::transact_and_close;
