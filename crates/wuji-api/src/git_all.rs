use crate::{GitFolder, GitHistory, GitObjects, GitRefs, GitRemote, GitRepo};

pub trait GitAll: GitRepo + GitRefs + GitObjects + GitHistory + GitFolder + GitRemote {}

impl<T: GitRepo + GitRefs + GitObjects + GitHistory + GitFolder + GitRemote + ?Sized> GitAll for T {}

const _: Option<&dyn GitAll> = None;
