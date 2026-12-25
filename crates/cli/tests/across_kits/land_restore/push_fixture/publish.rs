use wuji_api::LogOps;
use crate::support::with_land_log;
use wuji_system::System;
use super::{with_lock, Prepared, ACTOR};
use crate::land_restore::{owed_ops::refs, support::{require_publish_done, REQUIRE_NONE}};
use gitio::Git;
use wuji_types::PublishAnswer;

impl Prepared {
    pub fn publish(&self, git: &Git) -> PublishAnswer {
        with_lock(self, || { crate::support::with_op_log(git, &self.f.common, |log| log.recover()).unwrap(); with_land_log(git, |log| land::publish_with_push_judged_recorded(git, log, None::<(&gitio::Git, &oplog::Log<'_, gitio::Git>)>, &System, &refs(), ACTOR, true, false, Some(&REQUIRE_NONE))).map(|judged| require_publish_done(judged).answer) })
    }
}
