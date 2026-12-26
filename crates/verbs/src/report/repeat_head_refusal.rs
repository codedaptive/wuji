use super::{head_refusal, Holder, Report};

pub fn repeat_head_refusal(verb: &str, lines: Vec<String>, holder: Holder) -> Report {
    let next = format!("check out {} in the folder, then repeat the same command", holder.branch());
    head_refusal(verb, lines, &next)
}
