use crate::land_restore::support::Fixture;
use gitio::Git;
use wuji_types::Oid;
use land::Squash;

mod actor;
#[cfg(unix)]
mod answer;
#[cfg(unix)]
mod assert_finished;
#[cfg(unix)]
mod assert_inert_repeat;
#[cfg(unix)]
mod batch;
#[cfg(unix)]
mod child;
#[cfg(unix)]
mod done;
#[cfg(unix)]
mod foreign_push_on;
#[cfg(unix)]
mod kill_shim;
mod main;
mod new;
mod publish;
#[cfg(unix)]
mod publish_in_child;
#[cfg(unix)]
mod push_count;
#[cfg(unix)]
mod pushes;
#[cfg(unix)]
mod remote_tip;
#[cfg(unix)]
mod squash;
#[cfg(unix)]
mod state;
mod with_lock;
mod zone;

pub use actor::ACTOR;
#[cfg(unix)]
pub use answer::ANSWER;
#[cfg(unix)]
pub use done::done;
pub use main::MAIN;
#[cfg(unix)]
pub use squash::SQUASH;
pub use with_lock::with_lock;
pub use zone::ZONE;

#[cfg_attr(not(unix), allow(dead_code))]
pub struct Prepared { pub f: Fixture, pub base: Oid, pub new: Oid, pub squash: Squash, pub remote: Git }
