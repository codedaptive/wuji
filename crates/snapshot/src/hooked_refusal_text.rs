use wuji_types::HookedCommitRefusal;

pub(crate) fn hooked_refusal_text(refusal: &HookedCommitRefusal) -> String {
    format!("the {} hook refused the commit with exit code {}", refusal.hook, refusal.code)
}
