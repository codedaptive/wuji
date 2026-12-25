use super::Prepared;
use testkit::read_git_path_verb_kill_count;

impl Prepared {
    pub fn push_count(&self) -> usize {
        read_git_path_verb_kill_count(&self.kill_shim()).unwrap()
    }
}
