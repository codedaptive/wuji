#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MoveCause {
    Rebase,
    FastForward,
    Undo,
    Absorb,
    UndoAbsorb,
    Keep { attempt: u32 },
}
