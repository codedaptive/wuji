use crate::SnapshotOps;

pub trait SnapshotOwner {
    type Snapshot<'a>: SnapshotOps where Self: 'a;

    fn snapshot(&self) -> Self::Snapshot<'_>;
}
