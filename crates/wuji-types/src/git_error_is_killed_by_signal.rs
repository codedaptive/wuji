use crate::GitError;

impl GitError {
    pub fn is_killed_by_signal(&self) -> bool {
        let Some((head, signal)) = self.stderr.rsplit_once(" was stopped by signal ") else {
            return false;
        };
        let ran = |args: &[String]| {
            let run = format!("git {}", args.join(" "));
            !args.is_empty() && (head == run || head.ends_with(&format!("; {run}")))
        };
        let ran_in_folder = match self.args.as_slice() {
            [flag, _folder, rest @ ..] => flag == "-C" && ran(rest),
            _ => false,
        };
        self.code.is_none()
            && !signal.is_empty()
            && signal.bytes().all(|byte| byte.is_ascii_digit())
            && (ran(&self.args) || ran_in_folder)
    }
}
