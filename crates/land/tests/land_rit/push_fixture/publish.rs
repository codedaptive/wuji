use super::{with_lock, Prepared, ACTOR};
use crate::{owed_ops::refs, support::{require_publish_done, REQUIRE_NONE}};
use gitio::Git;
use land::PublishAnswer;

impl Prepared {
    pub fn publish(&self, git: &Git) -> PublishAnswer {
        with_lock(self, || { oplog::recover(git, &self.f.common).unwrap(); land::publish_with_push_checked(git, &refs(), ACTOR, true, Some(&REQUIRE_NONE)).map(require_publish_done) })
    }
}
