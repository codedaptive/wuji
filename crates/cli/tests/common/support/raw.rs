use gitio::Git;
use testkit::{raw_git, RawGitOpts};
use wuji_api::GitRepo;

pub fn raw(git: &Git, args: &[&str]) -> Vec<u8> { raw_git(git.repo(), args, &RawGitOpts::default()).stdout }
