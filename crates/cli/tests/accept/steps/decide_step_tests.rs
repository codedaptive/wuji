// codechi:test zut
use std::ffi::OsString;

use super::{decide_step, Decision, Gate, StepSpec};
use crate::report::Checks;
use crate::world::World;

fn body(_: &World, _: &mut Checks) {}

const AGENT_GATE: Gate = Gate::Env { var: "ACCEPT_AGENT", meaning: "an agent command" };

fn spec(gate: Gate, written: bool) -> StepSpec {
    StepSpec {
        number: 4,
        title: "the agent test",
        order: "ACCEPT-4",
        gate,
        body: written.then_some(body as fn(&World, &mut Checks)),
        world: World::new,
        fixture_failed: None,
    }
}

fn reason(decision: Decision) -> Option<String> {
    match decision {
        Decision::Run(_) => None,
        Decision::NotRun(reason) => Some(reason),
    }
}

fn unset(_: &str) -> Option<OsString> {
    None
}

#[test]
fn an_always_step_with_a_body_runs() {
    assert_eq!(reason(decide_step(&spec(Gate::Always, true), &unset, true)), None);
}

#[test]
fn a_step_with_no_body_names_its_order() {
    assert_eq!(reason(decide_step(&spec(Gate::Always, false), &unset, true)).as_deref(), Some("not written yet: ACCEPT-4"));
}

#[test]
fn an_unset_or_empty_variable_is_named_before_the_missing_body() {
    let empty = |_: &str| Some(OsString::new());
    for env in [&unset as &dyn Fn(&str) -> Option<OsString>, &empty] {
        assert_eq!(reason(decide_step(&spec(AGENT_GATE, false), env, true)).as_deref(), Some("set ACCEPT_AGENT to an agent command"));
        assert_eq!(reason(decide_step(&spec(AGENT_GATE, true), env, true)).as_deref(), Some("set ACCEPT_AGENT to an agent command"));
    }
}

#[test]
fn a_set_variable_lets_the_body_decide() {
    let set = |var: &str| (var == "ACCEPT_AGENT").then(|| OsString::from("claude -p"));
    assert_eq!(reason(decide_step(&spec(AGENT_GATE, true), &set, true)), None);
    assert_eq!(reason(decide_step(&spec(AGENT_GATE, false), &set, true)).as_deref(), Some("not written yet: ACCEPT-4"));
}

fn missing_tool(_: &dyn Fn(&str) -> Option<OsString>) -> Option<String> {
    Some("git's folder holds mootx01".into())
}

fn no_missing_tool(_: &dyn Fn(&str) -> Option<OsString>) -> Option<String> {
    None
}

fn unexpected_lacks(_: &dyn Fn(&str) -> Option<OsString>) -> Option<String> {
    panic!("lacks must not be called on unix")
}

#[test]
fn platform_gates_decide_before_environment_and_body() {
    let unix = Gate::Unix { reason: "a SIGKILL of the Wuji process: Windows has no signals" };
    let agent = Gate::EnvUnix {
        var: "ACCEPT_AGENT", meaning: "an agent command", reason: "the agent runs through sh -c",
    };
    let blocked = Gate::OffUnix { lacks: missing_tool };
    let clear = Gate::OffUnix { lacks: no_missing_tool };
    let rows = [
        ("unix gate off unix with body", unix, false, true, false, Some("a SIGKILL of the Wuji process: Windows has no signals")),
        ("unix gate off unix without body", unix, false, false, false, Some("a SIGKILL of the Wuji process: Windows has no signals")),
        ("unix gate on unix", unix, true, true, false, None),
        ("agent off unix set", agent, false, true, true, Some("the agent runs through sh -c")),
        ("agent off unix unset", agent, false, true, false, Some("the agent runs through sh -c")),
        ("agent on unix unset", agent, true, true, false, Some("set ACCEPT_AGENT to an agent command")),
        ("agent on unix set", agent, true, true, true, None),
        ("restricted tool off unix", blocked, false, true, false, Some("git's folder holds mootx01")),
        ("no restricted tool off unix", clear, false, true, false, None),
        ("restricted tool on unix", blocked, true, true, false, None),
        ("lacks not called on unix", Gate::OffUnix { lacks: unexpected_lacks }, true, true, false, None),
    ];
    for (row, gate, unix, written, is_set, expected) in rows {
        let env = |var: &str| (is_set && var == "ACCEPT_AGENT").then(|| OsString::from("agent"));
        assert_eq!(reason(decide_step(&spec(gate, written), &env, unix)).as_deref(), expected, "row {row}");
    }
}
