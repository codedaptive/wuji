use wuji_types::Oid;

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum RereviewPlan {
    NothingChanged,
    RangeDiff { reviewed_base: Oid, new_base: Oid },
}
