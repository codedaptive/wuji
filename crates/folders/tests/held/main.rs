// codechi:test rit
mod support;
#[cfg(unix)]
mod attempt_support;
#[cfg(unix)]
mod every_support;
mod maintenance_support;
mod move_support;
#[cfg(unix)]
mod set_aside_support;

mod force_remove_zero_head;
mod moves;
#[cfg(unix)]
mod remove_every;
mod repeat;
mod zone_paths;

pub(crate) const FOLDERS_WAIT: folders::LockWait<'static> = folders::LockWait {
    bound: std::time::Duration::from_secs(120),
    notify: &|_, _| {},
};
