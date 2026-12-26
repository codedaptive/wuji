use std::ffi::OsString;

#[derive(Debug, Clone, Copy)]
pub enum Gate {
    Always,
    Env { var: &'static str, meaning: &'static str },
    Unix { reason: &'static str },
    EnvUnix { var: &'static str, meaning: &'static str, reason: &'static str },
    OffUnix { lacks: fn(&dyn Fn(&str) -> Option<OsString>) -> Option<String> },
}
