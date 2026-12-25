use crate::FoldersOps;

pub trait FoldersOwner {
    type Folders<'a>: FoldersOps where Self: 'a;

    fn folders(&self) -> Self::Folders<'_>;
}
