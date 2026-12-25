use super::{StepSpec, AGENT, DISK, FLOW, GUARD, KILL, SHELL};

pub const DONE_LIST: [StepSpec; 6] = [SHELL, FLOW, GUARD, KILL, AGENT, DISK];
