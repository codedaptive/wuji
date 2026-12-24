use crate::JoinOps;

pub trait JoinOwner {
    type Join<'a>: JoinOps where Self: 'a;

    fn join(&self) -> Self::Join<'_>;
}
