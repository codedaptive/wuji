// codechi:test zit
#![cfg(unix)]

#[path = "support/plain_git/mod.rs"]
mod plain_git;
#[path = "promote_zit/fixture.rs"]
mod fixture;
#[path = "promote_zit/cases.rs"]
mod cases;
#[path = "promote_zit/guard.rs"]
mod guard;
#[path = "promote_zit/kills.rs"]
mod kills;
