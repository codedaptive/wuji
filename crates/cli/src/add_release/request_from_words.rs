use land::AddReleaseRequest;

use super::AddReleaseWords;

pub(crate) fn request_from_words(words: AddReleaseWords, actor: &str) -> AddReleaseRequest {
    AddReleaseRequest {
        ask: words.ask,
        from: words.from,
        from_roles: words.role_froms,
        policy_at: words.policy_at,
        dry_run: words.dry_run,
        actor: actor.to_string(),
    }
}
