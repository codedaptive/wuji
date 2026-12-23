use super::author_date::AUTHOR_DATE;
use super::author_email::AUTHOR_EMAIL;
use super::author_name::AUTHOR_NAME;
use super::support::Fixture;
use wuji_api::GitObjects;
use wuji_types::{Oid, Person};

pub fn author() -> Person {
    Person { name: AUTHOR_NAME.into(), email: AUTHOR_EMAIL.into(), date: Some(AUTHOR_DATE.into()) }
}

pub fn committer() -> Person {
    Person { name: "Committer".into(), email: "committer@example.invalid".into(), date: Some("1700000999 +0000".into()) }
}

impl Fixture {
    pub fn commit_tree(&self, tree: &Oid, parents: &[Oid], message: &str, committer: &Person) -> Oid {
        self.git.commit_tree(tree, parents, message, Some(&author()), Some(committer)).unwrap()
    }
}
