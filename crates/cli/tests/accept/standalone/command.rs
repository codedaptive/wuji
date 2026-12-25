use std::path::Path;
use super::{ref_moves::ref_moves, ref_snapshot, State};
use crate::stage::{read_reply, Reply};
use verbs::args::{find_verb, VerbKind};

impl State<'_> {
    pub fn command(&mut self, cwd: &Path, args: &[&str], allowed: &[&str]) -> Result<Reply, String> {
        let before = ref_snapshot(self.world, &self.work)?;
        let mut all = args.to_vec();
        if find_verb(args[0]).is_none_or(|verb| verb.kind != VerbKind::Agent) {
            all.extend(["--actor", "accept"]);
        }
        all.push("--json");
        let ran = self.world.ccwuji(cwd, &all);
        let reply = read_reply(&ran);
        if reply.report == crate::json::JsonValue::Null {
            if !ran.stdout.is_empty() { self.replies.push(ran.stdout.clone()); }
        } else {
            self.replies.push(reply.lines.join("\n"));
            let line = reply.text("line");
            if !line.is_empty() { self.replies.push(line); }
            if !reply.next.is_empty() { self.replies.push(reply.next.clone()); }
        }
        let after = ref_snapshot(self.world, &self.work)?;
        for name in ref_moves(&before, &after) {
            if !allowed.iter().any(|allowed| name == *allowed) {
                return Err(format!("unexpected ref moved: {name}; {}", reply.saw));
            }
        }
        Ok(reply)
    }
}
