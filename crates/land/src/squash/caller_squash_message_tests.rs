// codechi:test zut
use super::{caller_squash_message, SquashRequest};

#[test]
fn caller_trailers_follow_the_request_list() {
    let one: &[SquashRequest] = &[SquashRequest { request: "r1".into(), subjects: vec!["one".into()] }];
    let feature: &[(String, String)] = &[("Feature".into(), "x".into())];
    type Row<'a> = (&'a str, &'a str, &'a [SquashRequest], Option<&'a str>, &'a [(String, String)], &'a str);
    let rows: [Row<'_>; 12] = [
        (
            "subject and body", "land", one, Some("Fix the guard\n\nWhy.\n\nFeature: x"), feature,
            "Fix the guard\n\nWhy.\n\n- r1: one\n\nFeature: x\n",
        ),
        (
            "no trailer block", "land", one, Some("Fix the guard\n\nWhy."), &[],
            "Fix the guard\n\nWhy.\n\n- r1: one\n",
        ),
        ("no caller", "land", one, None, &[], "land: 1 requests\n\n- r1: one\n"),
        ("subject only", "land", one, Some("Feature: x"), feature, "Feature: x\n\n- r1: one\n"),
        ("no requests", "land", &[], Some("Fix\n\nFeature: x"), feature, "Fix\n\nFeature: x\n"),
        (
            "finding at column zero", "land", one,
            Some("Fix\n\nFIX-FORWARD: a.rs:1 sev 2 (land) code-wrong: y\nFeature: x"),
            &[("FIX-FORWARD".into(), "a.rs:1 sev 2 (land) code-wrong: y".into()), ("Feature".into(), "x".into())],
            "Fix\n\n- r1: one\n\nFIX-FORWARD: a.rs:1 sev 2 (land) code-wrong: y\nFeature: x\n",
        ),
        (
            "finding list", "land", one, Some("Fix\n\nFIX-FORWARD:\n- a.rs:1 sev 2 (land) code-wrong: y"), &[],
            "Fix\n\nFIX-FORWARD:\n- a.rs:1 sev 2 (land) code-wrong: y\n\n- r1: one\n",
        ),
        (
            "reserved keys", "land", one, Some("Fix\n\nFeature: x\nWuji-Change-Id: Iabc\nmortar-zone: z"),
            &[
                ("Feature".into(), "x".into()),
                ("Wuji-Change-Id".into(), "Iabc".into()),
                ("mortar-zone".into(), "z".into()),
            ],
            "Fix\n\nWuji-Change-Id: Iabc\nmortar-zone: z\n\n- r1: one\n\nFeature: x\n",
        ),
        (
            "only reserved keys", "land", one, Some("Fix\n\n\nWuji-Zone: z"), &[("Wuji-Zone".into(), "z".into())],
            "Fix\n\n\nWuji-Zone: z\n\n- r1: one\n",
        ),
        (
            "continuation", "land", one, Some("Fix\n\nFeature: x\n  more"), &[("Feature".into(), "x more".into())],
            "Fix\n\n- r1: one\n\nFeature: x\n  more\n",
        ),
        (
            "outer whitespace", "land", one, Some(" \n Fix the guard\n\nWhy.\n\nFeature: x  \n\n \t"), feature,
            "Fix the guard\n\nWhy.\n\n- r1: one\n\nFeature: x\n",
        ),
        (
            "reserved continuation and blank runs", "land", one,
            Some("Fix\n \n\nWhy.\n\t\n \nWUJI-Zone: z\n\tmore\nFeature: x"),
            &[("WUJI-Zone".into(), "z more".into()), ("Feature".into(), "x".into())],
            "Fix\n \n\nWhy.\n\nWUJI-Zone: z\n\tmore\n\n- r1: one\n\nFeature: x\n",
        ),
    ];
    for (name, zone, requests, caller, trailers, expected) in rows {
        assert_eq!(caller_squash_message(zone, requests, caller, trailers), expected, "{name}");
    }
}
