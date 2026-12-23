use crate::LogOps;

pub trait LogOwner {
    type Log<'a>: LogOps where Self: 'a;

    fn log(&self) -> Self::Log<'_>;
}
