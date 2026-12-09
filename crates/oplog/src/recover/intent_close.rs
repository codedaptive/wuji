//! How the caller closes an open intent with close_intent.
//! A bare type; crates/oplog/tests/oplog/remote_close_record.rs exercises it through close_intent.

use gitio::Oid;

/// The outcome the caller saw for the op.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IntentClose {
    /// The op's moves were made: the closing record is done, its result Moved.
    Done,
    /// The caller found the refs it names short: each with the value it holds now (None: absent); other moves
    /// of the op may have reached the remote. The closing record is failed, its result NotMoved { refs }.
    Failed { refs: Vec<(String, Option<Oid>)> },
}
