use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

use gitio::Git;
use testkit::TestRepo;
use wuji_types::{GuardState, HookState, LandRefs};

pub(super) const CONFIG: &str = "{\"origin_branch\":\"main\",\"integration_branch\":\"integration\",\"remote\":\"origin\"}\n";
pub(super) const REFERENCE_TRANSACTION: &str = "#!/bin/sh\nexec ccwuji guard-hook reference-transaction \"$@\"\n";
pub(super) const PRE_PUSH: &str = "#!/bin/sh\nexec ccwuji guard-hook pre-push \"$@\"\n";
pub(super) const FOREIGN: &str = "#!/bin/sh\nexit 0\n";

pub(super) fn git(dir: &Path) -> Git {
    Git::new(dir)
}

pub(super) fn refs() -> LandRefs {
    LandRefs {
        origin_branch: "main".to_string(),
        integration_branch: "integration".to_string(),
        remote: "origin".to_string(),
    }
}

pub(super) fn repo() -> (TestRepo, PathBuf) {
    let repo = TestRepo::new().unwrap();
    let root = wuji_types::git_path(&repo.path.canonicalize().unwrap());
    (repo, root)
}

#[cfg(unix)]
pub(super) fn hook_mode(path: &Path) -> u32 {
    fs::metadata(path).unwrap().permissions().mode() & 0o7777
}

#[cfg(unix)]
pub(super) fn put_ccwuji_on_path(hook: &Path) {
    let installed = fs::read_to_string(hook).unwrap();
    let bin = Path::new(env!("CARGO_BIN_EXE_ccwuji")).parent().unwrap();
    let dir = bin.to_str().unwrap().replace('\'', "'\\''");
    fs::write(hook, format!("#!/bin/sh\nexport PATH='{dir}':\"$PATH\"\n{installed}")).unwrap();
}

pub(super) fn installed(hooks_dir: PathBuf) -> GuardState {
    GuardState {
        refs: Some(refs()),
        protected: vec![],
        hooks_dir,
        reference_transaction: HookState::Wuji,
        pre_push: HookState::Wuji,
        shared: None,
        relative: None,
    }
}
