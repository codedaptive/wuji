use super::request_squash_name;

pub fn is_request_squash(message: &str) -> bool {
    request_squash_name(message).is_some()
}
