use crate::HookedCommitRefusal;

pub fn hooked_refusal_text(refusal: &HookedCommitRefusal) -> String {
    format!("the {} hook refused the commit with exit code {}", refusal.hook, refusal.code)
}
