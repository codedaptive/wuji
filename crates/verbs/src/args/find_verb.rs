use super::{VerbSpec, VERBS};

pub fn find_verb(name: &str) -> Option<&'static VerbSpec> {
    VERBS.iter().find(|verb| verb.name == name)
}
