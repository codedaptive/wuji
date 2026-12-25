use crate::LandOps;

pub trait LandOwner {
    type Land<'a>: LandOps where Self: 'a;

    fn land(&self) -> Self::Land<'_>;
}
