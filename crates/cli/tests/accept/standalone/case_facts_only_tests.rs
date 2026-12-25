use super::case_facts_only::case_facts_only;

#[test]
fn replies_pass_only_when_they_hold_facts() {
    let rows: [(&[&str], Result<&str, &str>); 11] = [
        (&["waiting for tests"], Err("reply contains non-VCS guidance: waiting for tests")),
        (&["running the tests"], Err("reply contains non-VCS guidance: running the tests")),
        (&["judging tests"], Err("reply contains non-VCS guidance: judging tests")),
        (&["run tests"], Err("reply contains non-VCS guidance: run tests")),
        (&["the zone"], Err("reply contains non-VCS guidance: the zone")),
        (&["a request"], Err("reply contains non-VCS guidance: a request")),
        (&["your work order"], Err("reply contains non-VCS guidance: your work order")),
        (&["joined: main moved to work-a"], Ok("1 reply texts contain facts only")),
        (&["tests in the tree are unchanged"], Ok("1 reply texts contain facts only")),
        (&["run ccwuji join again"], Ok("1 reply texts contain facts only")),
        (&[], Err("no reply to check")),
    ];
    for (texts, expected) in rows {
        let replies: Vec<String> = texts.iter().map(|text| text.to_string()).collect();
        assert_eq!(case_facts_only(&replies), expected.map(str::to_string).map_err(str::to_string), "row {texts:?}");
    }
}
