#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PidState {
    Dead,
    Zombie,
    Alive(Option<u64>),
}
