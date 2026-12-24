use super::support::Fixture;
use std::fs;
use testkit::{path_with_first, test_child, write_git_path_shim};

const SHIM: &[u8] =
    br#"for verb in ls-tree read-tree update-index write-tree commit-tree update-ref; do
  if has_arg "$verb" "$@"; then printf '%s\n' "$verb" >>"$JOIN_RIT_TRACE"; break; fi
done
exec "$real_git" "$@"
"#;

impl Fixture {
    pub fn answer_in_shim(&self) -> String {
        let dir = self.repo.path.join(".git");
        let shim = dir.join("rit-shim");
        fs::create_dir_all(&shim).unwrap();
        write_git_path_shim(&shim, SHIM).unwrap();
        let answer = dir.join("rit-answer");
        let output = test_child("join_restore::support::resolve_worker")
            .unwrap()
            .env("PATH", path_with_first(&shim))
            .env("JOIN_RIT_TRACE", dir.join("rit-trace"))
            .env("JOIN_RIT_REPO", &self.repo.path)
            .env("JOIN_RIT_TREE", self.tree.as_str())
            .env("JOIN_RIT_ANSWER", &answer)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "resolve worker failed:\n{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        fs::read_to_string(&answer).unwrap()
    }
}
