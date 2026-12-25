use super::hook_value::HookValue;

pub struct HookLine<'a> {
    pub refname: &'a str,
    pub old: HookValue,
    pub new: HookValue,
}
