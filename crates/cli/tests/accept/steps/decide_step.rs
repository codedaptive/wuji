use std::ffi::OsString;

use super::{Decision, Gate, StepSpec};

pub fn decide_step(spec: &StepSpec, env: &dyn Fn(&str) -> Option<OsString>, unix: bool) -> Decision {
    let blocked = match spec.gate {
        Gate::Unix { reason } | Gate::EnvUnix { reason, .. } if !unix => Some(reason.to_string()),
        Gate::OffUnix { lacks } if !unix => lacks(env),
        Gate::Env { var, meaning } | Gate::EnvUnix { var, meaning, .. } => {
            env(var).is_none_or(|value| value.is_empty()).then(|| format!("set {var} to {meaning}"))
        }
        Gate::Always | Gate::Unix { .. } | Gate::OffUnix { .. } => None,
    };
    if let Some(reason) = blocked {
        return Decision::NotRun(reason);
    }
    match spec.body {
        Some(body) => Decision::Run(body),
        None => Decision::NotRun(format!("not written yet: {}", spec.order)),
    }
}
