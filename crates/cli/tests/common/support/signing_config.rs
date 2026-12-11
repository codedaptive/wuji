use std::path::Path;
use testkit::{raw_git, RawGitOpts};

pub fn signing_config(repo: &Path, tmp: &Path) {
    let signer = tmp.join("fake-signer");
    super::script(&signer, b"#!/bin/sh\necho fake signer: no secret key >&2\necho fake signer: second line >&2\nexit 1\n");
    for (key, value) in [("commit.gpgSign", "true"), ("gpg.program", signer.to_str().unwrap())] {
        raw_git(repo, &["config", "--local", key, value], &RawGitOpts::default());
    }
}
