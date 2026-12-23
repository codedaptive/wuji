use super::run_output;
use gitio::Git;

pub fn run(git: &Git, args: &[&str]) -> Vec<u8> {
    let output = run_output(git, args);
    assert!(
        output.status.success(),
        "git {args:?}: {}: {}", output.status, String::from_utf8_lossy(&output.stderr)
    );
    output.stdout
}
