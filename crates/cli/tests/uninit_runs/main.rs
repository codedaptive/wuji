#[allow(dead_code)]
#[path = "../common/json.rs"]
mod json;
#[allow(dead_code)]
#[path = "../common/support/mod.rs"]
mod support;
mod uninit;
mod checkouts;
mod refusals;
mod hooks;
mod recovery;
mod leftover;
mod no_config;
mod config_toml;
#[cfg(unix)]
mod uninit_kill;
