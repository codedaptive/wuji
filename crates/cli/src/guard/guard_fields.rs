use wuji_types::{GuardState, HookState, LandRefs};

use verbs::report::OutValue;

pub fn guard_fields(state: &GuardState) -> Vec<(String, OutValue)> {
    let from_config = |name: fn(&LandRefs) -> &String| {
        state.refs.as_ref().map_or(OutValue::Null, |refs| OutValue::Text(name(refs).clone()))
    };
    vec![
        ("hooks_dir".to_string(), OutValue::Text(state.hooks_dir.display().to_string())),
        ("reference_transaction".to_string(), hook_text(state.reference_transaction)),
        ("pre_push".to_string(), hook_text(state.pre_push)),
        ("origin_branch".to_string(), from_config(|refs| &refs.origin_branch)),
        ("integration_branch".to_string(), from_config(|refs| &refs.integration_branch)),
        ("remote".to_string(), from_config(|refs| &refs.remote)),
        ("protected".to_string(), OutValue::Texts(state.protected.clone())),
    ]
}

fn hook_text(hook: HookState) -> OutValue {
    let text = match hook {
        HookState::Missing => "missing",
        HookState::Wuji => "wuji",
        HookState::Foreign => "foreign",
    };
    OutValue::Text(text.to_string())
}
