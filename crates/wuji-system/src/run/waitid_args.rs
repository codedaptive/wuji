#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct WaitidArgs {
    pub(crate) idtype: u32,
    pub(crate) options: i32,
}
