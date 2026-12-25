use wuji_types::HookState;

pub(crate) fn decide_uninstall(hooks: &[(&str, HookState)]) -> Vec<String> {
    let mut names: Vec<String> = hooks
        .iter()
        .filter(|(_, state)| *state == HookState::Wuji)
        .map(|(name, _)| name.to_string())
        .collect();
    names.sort_unstable();
    names
}
