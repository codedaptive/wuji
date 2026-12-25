use super::{head_refusal, Report};

pub fn repeat_head_refusal(verb: &str, lines: Vec<String>) -> Report {
    head_refusal(verb, lines, "check out the request's branch in the folder, then repeat the same command")
}
