// codechi:test rit
use super::bisect_world::{assert_clean, bisect_between, build, check_script, off_main, Third};
use land::{BisectError, TestCommand};
#[cfg(unix)]
use {
    super::bisect_world::{assert_probes_removed, IDS},
    land::{BisectAnswer, Culprit},
    wuji_types::ChangeId,
};

#[cfg(unix)]
#[test]
fn bisect_names_the_merge_landing_that_broke_the_script() {
    let history = build(Third::Merge("exit 1\n"));
    let report = bisect_between(&history, &history.landings[0], &history.landings[5], &check_script()).unwrap();
    let expected = Culprit {
        commit: history.landings[3].clone(),
        change_id: Some(ChangeId::parse(IDS[2]).unwrap()),
        zone: Some("zone-three".into()),
    };
    assert_eq!(report.answer, BisectAnswer::Culprit(expected));
    assert_probes_removed(&history, &report);
}

#[test]
fn a_command_that_cannot_start_stops_the_search() {
    let history = build(Third::Merge("exit 1\n"));
    let command = TestCommand { program: "/nonexistent/wuji-no-such-program".into(), args: vec![] };
    let result = bisect_between(&history, &history.landings[0], &history.landings[5], &command);
    let Err(BisectError::ProbeCouldNotRun { commit, .. }) = &result else {
        panic!("not ProbeCouldNotRun: {result:?}")
    };
    assert_eq!(*commit, history.landings[5]);
    assert_clean(&history);
}

#[test]
fn a_last_pass_off_the_first_parent_line_is_refused() {
    let history = build(Third::Merge("exit 1\n"));
    let squash = history.squash.clone().unwrap();
    let result = bisect_between(&history, &squash, &history.landings[5], &check_script());
    let Err(BisectError::OffTheLine { last_pass, failed }) = &result else { panic!("not OffTheLine: {result:?}") };
    assert_eq!((last_pass, failed), (&squash, &history.landings[5]));
    assert_clean(&history);
}

#[test]
fn a_failed_commit_off_origin_is_refused() {
    let history = build(Third::Merge("exit 1\n"));
    let side = off_main(&history);
    let result = bisect_between(&history, &history.landings[0], &side, &check_script());
    let Err(BisectError::NotOnOrigin { failed, origin_branch }) = &result else {
        panic!("not NotOnOrigin: {result:?}")
    };
    assert_eq!((failed, origin_branch.as_str()), (&side, "main"));
    assert_clean(&history);
}

#[cfg(unix)]
#[test]
fn a_landing_without_trailers_is_still_named() {
    let history = build(Third::PlainFastForward("exit 1\n"));
    let report = bisect_between(&history, &history.landings[0], &history.landings[5], &check_script()).unwrap();
    let expected = Culprit { commit: history.landings[3].clone(), change_id: None, zone: None };
    assert_eq!(report.answer, BisectAnswer::Culprit(expected));
    assert!(report.to_string().contains("carries no squash trailers"), "{report}");
    assert_probes_removed(&history, &report);
}
