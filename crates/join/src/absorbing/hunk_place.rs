//! HunkPlace: where one hunk of a fix goes. A declaration only; hunk_home_tests exercises it.

/// A hunk's home: the own commit `C` it folds into, or Left with why it stays in the folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum HunkPlace<C> {
    Home(C),
    Left(&'static str),
}
