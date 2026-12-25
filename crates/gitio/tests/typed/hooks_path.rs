// codechi:test zit
use wuji_api::GitRepo;
use crate::fixture::repo;
use crate::support::raw_opts;
use gitio::Git;
use testkit::raw_git;

#[test]
fn hooks_path() {
    if std::env::var_os("GITIO_HOOKS_PATH_CHILD").is_none() {
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "hooks_path::hooks_path", "--nocapture"])
            .env("GITIO_HOOKS_PATH_CHILD", "1")
            .env("GIT_CONFIG_NOSYSTEM", "1")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .stderr(std::process::Stdio::inherit())
            .output().unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stdout));
        return;
    }
    crate::rows([
        ("default", (None, ".git/hooks")),
        ("relative", (Some("custom"), "custom")),
    ], |(setting, expected)| {
        let r = repo();
        if let Some(path) = setting {
            raw_git(&r.path, &["config", "--local", "core.hooksPath", path], &raw_opts());
        }
        let nested = r.path.join("nested");
        std::fs::create_dir(&nested).unwrap();
        let actual = Git::new(nested).hooks_path().unwrap();
        assert!(actual.is_absolute());
        assert_eq!(actual, wuji_types::git_path(&r.path.canonicalize().unwrap()).join(expected));
    });
}
