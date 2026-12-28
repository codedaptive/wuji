mod hook_script;
#[cfg(unix)]
mod write_vanish_shim;
#[cfg(unix)]
#[allow(unused_imports)]
pub use write_vanish_shim::write_vanish_shim;
#[cfg(unix)]
mod signing_config;
#[cfg(unix)]
#[allow(unused_imports)]
pub use signing_config::signing_config;
#[allow(unused_imports)]
pub use hook_script::write_hook;
mod fixture_config;
pub mod fixture_partners;
mod fixture_formatter;
mod fixture_plain;
mod fixture_copied;
mod fixture_template;
pub use fixture_template::fixture_template;
mod shape;
pub use shape::Shape;
mod main_shape;
use main_shape::MainShape;
mod plain_shape;
use plain_shape::PlainShape;
mod partners_shape;
use partners_shape::PartnersShape;
mod repo_dir;
pub use repo_dir::RepoDir;
mod fixture_zone;
mod child_env;
pub use child_env::ChildEnv;
mod folder_usage;
#[allow(unused_imports)]
pub use folder_usage::FOLDER_USAGE;
mod git_words;
#[allow(unused_imports)]
pub use git_words::GIT_WORDS;
mod pass_testkit_real_git;
#[allow(unused_imports)]
pub use pass_testkit_real_git::pass_testkit_real_git;
mod set_identity;
pub use set_identity::set_identity;
mod stdin;
pub use stdin::stdin;
mod release_held_lock;
#[allow(unused_imports)]
pub use release_held_lock::release_held_lock;
mod with_land_log;
#[allow(unused_imports)]
pub use with_land_log::with_land_log;
mod with_op_log;
#[allow(unused_imports)]
pub use with_op_log::with_op_log;
mod with_store;
#[allow(unused_imports)]
pub use with_store::with_store;
mod write_fixture_config;
mod write_fixture_flags;
pub use fixture_config::FixtureConfig as Config;
pub use fixture_formatter::FixtureFormatter as FormatterConfig;
pub use fixture_zone::FixtureZone as ZoneConfig;
pub use write_fixture_config::write_fixture_config;
#[allow(unused_imports)]
pub use write_fixture_flags::write_fixture_flags;
mod fixture;
#[allow(unused_imports)]
pub use fixture::Fixture;
mod main_repo;
use main_repo::main_repo;
mod main_config;
use main_config::main_config;
mod zone_paths;
use zone_paths::zone_paths;
mod configure_main;
use configure_main::configure_main;
mod setup;
#[allow(unused_imports)]
pub use setup::setup;
mod raw;
#[allow(unused_imports)]
pub use raw::raw;
mod oid;
#[allow(unused_imports)]
pub use oid::oid;
mod write;
#[allow(unused_imports)]
pub use write::write;
#[cfg(unix)]
mod script;
#[cfg(unix)]
#[allow(unused_imports)]
pub use script::script;
mod own_dir;
#[allow(unused_imports)]
pub use own_dir::OwnDir;
mod join_wait;
#[allow(unused_imports)]
pub use join_wait::join_wait;

pub const REQUEST: &str = "refs/heads/req/core/task";
pub const ZONE: &str = "refs/heads/zone/core";
pub const SNAP: &str = "refs/wuji/snap/core/task";
