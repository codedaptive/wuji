use super::{Prepared, ANSWER};
use wuji_types::{PublishJudged, PublishRecordedError};

impl Prepared {
    pub fn publish_in_child(&self, expected: Result<PublishJudged, PublishRecordedError>) {
        let output = self.child("land_restore::push_kill::rit_publish_worker", &self.kill_shim()).output().unwrap();
        assert!(output.status.success(), "publish worker failed: {output:?}");
        let stdout = String::from_utf8(output.stdout).unwrap();
        let answers = stdout.lines().filter_map(|line| line.strip_prefix(ANSWER)).collect::<Vec<_>>();
        assert_eq!(answers, vec![format!("{expected:?}")]);
    }
}
