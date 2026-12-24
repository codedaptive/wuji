// codechi:test zit
use git_memory::GitMemory;
use join_memory::{JoinMemory, JoinMemoryAnswer};
use land::{back_out_batch, culprit_resolution, land_batch_checked_settling, land_batch_checked_with_resolution, read_landing_resolutions, read_landing_status, BatchBackOutAnswer, BatchLandAnswer, EvidenceChecked, EvidenceRule, LandRefs, ResolvedLandAnswer, Squash};
use oplog_memory::LogMemory;
use std::path::Path;
use system_memory::Memory;
use wuji_api::{FileSystem, GitHistory, GitObjects, GitRefs, LogOps};
use wuji_types::{ChangeId, Oid, OpPhase, Receipts, RefUpdate, Settled, UpdateRefsOutcome};

const ID: &str = "klmnopqrstuvwxyzklmnopqrstuvwxyz";

fn commit(git: &GitMemory, parent: Option<&Oid>, files: &[(&str, &str)], message: &str) -> Oid {
    let files: Vec<_> = files.iter().map(|(name, text)| ((*name).into(), git.write_blob(text.as_bytes()).unwrap())).collect();
    let tree = git.tree_of_files(&files).unwrap();
    git.commit_tree(&tree, &parent.cloned().into_iter().collect::<Vec<_>>(), message, None, None).unwrap()
}

fn land_batch_checked_with_resolution_cases(case: &str) {
        let git = GitMemory::new("/resolution");
        let fs = Memory::new();
        let log = LogMemory::new(&git);
        let join = JoinMemory::new(&git);
        let base = commit(&git, None, &[("a.txt", "base\n")], "base\n");
        let squash_commit = commit(&git, Some(&base), &[("a.txt", "squash\n")], &format!("squash\n\nWuji-Change-Id: {ID}\nWuji-Zone: land\n"));
        let origin = if case == "fast_forward" { base.clone() } else if case == "clean_merge" {
            commit(&git, Some(&base), &[("a.txt", "base\n"), ("other.txt", "origin\n")], "origin\n")
        } else { commit(&git, Some(&base), &[("a.txt", "origin\n")], "origin\n") };
        let files = if case == "outside" { vec![("a.txt", "resolved\n"), ("x.txt", "extra\n")] } else if case == "directory" { vec![("a.txt/x.txt", "x\n")] } else { vec![("a.txt", "resolved\n")] };
        let resolution = commit(&git, Some(&origin), &files, "resolve\n");
        let updates = ["main", "integration"].map(|name| RefUpdate { refname: format!("refs/heads/{name}"), old: None, new: origin.clone() });
        assert_eq!(git.update_refs(&updates).unwrap(), UpdateRefsOutcome::Updated);
        let refs = LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() };
        let squash = Squash { commit: squash_commit.clone(), change_id: ChangeId::parse(ID).unwrap(), source: base, requests: vec![] };
        let rule = EvidenceRule { land: if case == "missing_evidence" { vec!["approval".into()] } else { vec![] }, publish: vec![] };
        let receipts = Receipts(&|_: &Path| false);
        if case != "fast_forward" && case != "missing_evidence" && case != "clean_merge" {
            let outcome = git.merge_tree(&origin, None, &origin, &squash_commit).unwrap();
            join.set_answer(JoinMemoryAnswer::SettleReceipts(Ok(Settled { answer: outcome, settled: vec![] })));
        }
        let result = land_batch_checked_with_resolution(&git, &log, &join, &fs, &refs, &squash, &resolution, "zit@host", Some(&rule), &receipts).unwrap().answer;
        if case == "missing_evidence" || case == "fast_forward" || case == "clean_merge" || case == "outside" || case == "directory" {
            let expected = match case {
                "missing_evidence" => EvidenceChecked::EvidenceMissing { commit: squash_commit, names: vec!["approval".into()] },
                "outside" => EvidenceChecked::Done(ResolvedLandAnswer::OutsideConflicts { paths: vec!["x.txt".into()] }),
                "directory" => EvidenceChecked::Done(ResolvedLandAnswer::OutsideConflicts { paths: vec!["a.txt/x.txt".into()] }),
                _ => EvidenceChecked::Done(ResolvedLandAnswer::NotConflicted),
            };
            assert_eq!(result, expected, "{case}");
            assert_eq!(git.read_ref("refs/heads/integration").unwrap(), Some(origin), "{case}");
            assert_eq!(fs.read(Path::new("/resolution/.git/wuji/landing.json")).unwrap(), None, "{case}");
            assert!(log.read_op_log().unwrap().records.is_empty(), "{case}");
            return;
        }
        let EvidenceChecked::Done(ResolvedLandAnswer::Batch(BatchLandAnswer::Landed { integration })) = result else { panic!("{case}: expected a resolved landing"); };
        let info = git.commit_info(&integration).unwrap();
        assert_eq!(info.tree, git.commit_info(&resolution).unwrap().tree, "{case}");
        assert_eq!(info.parents, vec![origin.clone(), squash_commit.clone()], "{case}");
        assert_eq!(info.message, format!("land {ID} (land)\n"), "{case}");
        assert_eq!(git.read_ref("refs/heads/integration").unwrap(), Some(integration.clone()), "{case}");
        assert_eq!(read_landing_resolutions(&git, &fs).unwrap(), Some(vec![(ID.into(), resolution.clone())]), "{case}");
        assert_eq!(read_landing_status(&git, &log, &fs, &refs).unwrap().unwrap().resolution, Some(resolution.clone()), "{case}");
        assert_eq!(culprit_resolution(&log, &integration).unwrap(), Some(resolution.clone()), "{case}");
        let records = log.read_valued_log().unwrap().records;
        assert_eq!((records.last().unwrap().record.kind.as_str(), records.last().unwrap().record.phase), ("land", OpPhase::Done), "{case}");
        let blob = git.write_blob(b"resolved\n").unwrap();
        assert_eq!(records.last().unwrap().values, vec![("resolution".into(), resolution.to_string()), ("resolved a.txt".into(), blob.to_string())], "{case}");
        let state = format!("{{\"change_id\":\"{ID}\",\"zone\":\"land\",\"squash\":\"{squash_commit}\",\"origin_at_start\":\"{origin}\",\"integration\":\"{integration}\",\"resolution\":\"{resolution}\",\"resolved\":[\"a.txt\"]}}\n");
        assert_eq!(fs.read(Path::new("/resolution/.git/wuji/landing.json")).unwrap(), Some(state.into_bytes()), "{case}");
        if case == "repeat" {
            let other = commit(&git, Some(&origin), &[("a.txt", "different\n")], "other\n");
            let again = land_batch_checked_with_resolution(&git, &log, &join, &fs, &refs, &squash, &other, "zit@host", Some(&rule), &receipts).unwrap().answer;
            assert_eq!(again, EvidenceChecked::Done(ResolvedLandAnswer::Batch(BatchLandAnswer::Landed { integration: integration.clone() })));
            assert_eq!(log.read_valued_log().unwrap().records, records);
        }
        if case == "back_out" {
            let id = ChangeId::parse(ID).unwrap();
            assert_eq!(back_out_batch(&git, &log, &fs, &refs, "zit@host").unwrap(), BatchBackOutAnswer::BackedOut { change_id: id.clone(), change_ids: vec![id] });
            assert_eq!(git.read_ref("refs/heads/integration").unwrap(), Some(origin));
            assert_eq!(fs.read(Path::new("/resolution/.git/wuji/landing.json")).unwrap(), None);
        }
}

macro_rules! resolution_cases {
    ($($name:ident => $case:literal),+ $(,)?) => { $(
        #[test]
        fn $name() { land_batch_checked_with_resolution_cases($case); }
    )+ };
}

resolution_cases! {
    resolved => "resolved",
    fast_forward => "fast_forward",
    clean_merge => "clean_merge",
    outside => "outside",
    directory => "directory",
    missing_evidence => "missing_evidence",
    repeat => "repeat",
    back_out => "back_out",
}

#[test]
fn plain_landing_has_no_resolution() {
    let git = GitMemory::new("/plain-resolution");
    let fs = Memory::new();
    let log = LogMemory::new(&git);
    let join = JoinMemory::new(&git);
    let base = commit(&git, None, &[("a.txt", "base\n")], "base\n");
    let tip = commit(&git, Some(&base), &[("a.txt", "squash\n")], &format!("squash\n\nWuji-Change-Id: {ID}\nWuji-Zone: land\n"));
    let origin = commit(&git, Some(&base), &[("a.txt", "base\n"), ("other.txt", "origin\n")], "origin\n");
    let updates = ["main", "integration"].map(|name| RefUpdate { refname: format!("refs/heads/{name}"), old: None, new: origin.clone() });
    assert_eq!(git.update_refs(&updates).unwrap(), UpdateRefsOutcome::Updated);
    let refs = LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() };
    let squash = Squash { commit: tip.clone(), change_id: ChangeId::parse(ID).unwrap(), source: base, requests: vec![] };
    let rule = EvidenceRule { land: vec![], publish: vec![] };
    let answer = land_batch_checked_settling(&git, &log, &join, &fs, &refs, &squash, "zit@host", Some(&rule), &Receipts(&|_: &Path| false)).unwrap().answer;
    let EvidenceChecked::Done(BatchLandAnswer::Landed { integration }) = answer else { panic!("expected a clean merge landing"); };
    assert_eq!(git.commit_info(&integration).unwrap().parents, vec![origin, tip]);
    assert_eq!(culprit_resolution(&log, &integration).unwrap(), None);
    assert_eq!(read_landing_resolutions(&git, &fs).unwrap(), Some(vec![]));
    assert_eq!(read_landing_status(&git, &log, &fs, &refs).unwrap().unwrap().resolution, None);
}
