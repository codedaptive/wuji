/// Missing: no file. Wuji: exactly the script the guard writes for that hook, or the one it wrote before the
/// rename. Foreign: anything else.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HookState {
    Missing,
    Wuji,
    Foreign,
}
