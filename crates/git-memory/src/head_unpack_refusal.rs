use wuji_types::GitError;

pub(crate) fn head_unpack_refusal() -> GitError {
    GitError {
        args: ["read-tree", "-m", "-u", "HEAD"].map(String::from).into(),
        code: Some(128),
        stderr: "fatal: failed to unpack tree object HEAD".into(),
    }
}
