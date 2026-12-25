// codechi:test rit
use std::fs;

use super::state_codec_fixture::{State, CID};

#[test]
fn rit_hand_written_text_reads_into_every_publicly_observable_field() {
    let s = State::new("land"); let text = s.text("land"); s.seed_for_read(&text);
    s.assert_public_read(&text, Some("refs/wuji/squash/land"));
}
#[test]
fn rit_the_trailing_newline_is_optional() {
    let s = State::new("land"); let text = s.text("land"); let text = text.strip_suffix('\n').unwrap();
    s.seed_for_read(text); s.assert_public_read(text, Some("refs/wuji/squash/land"));
}
#[test]
fn rit_escapes_encode_never_writes_are_read_as_json() {
    let s = State::new("land/x"); let text = s.text(r#"land\/x"#); s.seed_for_read(&text);
    s.assert_public_read(&text, Some("refs/wuji/squash/land/x"));
}
#[test]
fn rit_a_missing_landing_state_key_is_refused() {
    let s = State::new("land"); let text = s.text("land").replace(",\"zone\":\"land\"", "");
    assert_eq!(s.refusal(&text), "expected ,\"zone\": at byte 47");
}
#[test]
fn rit_landing_state_keys_out_of_order_are_refused() {
    let s = State::new("land");
    let old = format!("\"origin_at_start\":\"{}\",\"integration\":\"{}\"", s.origin, s.integration);
    let new = format!("\"integration\":\"{}\",\"origin_at_start\":\"{}\"", s.integration, s.origin);
    let text = s.text("land").replace(&old, &new);
    assert!(text.find("\"integration\"") < text.find("\"origin_at_start\""));
    assert_eq!(s.refusal(&text), "expected ,\"origin_at_start\": at byte 113");
}
#[test]
fn rit_a_bad_object_id_is_refused_naming_the_byte() {
    let s = State::new("land"); let text = s.text("land").replace(s.squash.commit.as_str(), "1111");
    let reason = s.refusal(&text); assert!(reason.starts_with("at byte 71: "), "{reason}");
}
#[test]
fn rit_a_bad_change_id_is_refused_naming_the_byte() {
    let s = State::new("land"); let text = s.text("land").replace(CID, "abcdefabcdefabcdefabcdefabcdefab");
    let reason = s.refusal(&text); assert!(reason.starts_with("at byte 13: "), "{reason}");
}
#[test]
fn rit_text_after_the_landing_state_brace_is_refused() {
    let s = State::new("land");
    for junk in [" ", "\n", "x", "{}"] {
        assert_eq!(s.refusal(&format!("{}{junk}", s.text("land"))),
            "expected the closing brace and the end of the text at byte 231", "{junk:?}");
    }
}
#[test]
fn rit_landing_state_whitespace_and_empty_text_are_refused() {
    let s = State::new("land"); let text = s.text("land").replace("\"zone\":", "\"zone\": ");
    assert_eq!(s.refusal(&text), "expected \" at byte 55");
    assert_eq!(s.refusal(""), "expected {\"change_id\": at byte 0");
}
#[test]
fn rit_a_landing_state_string_that_ends_early_is_refused_saying_why() {
    let s = State::new("land");
    assert_eq!(s.refusal("{\"change_id\":\"klmn"),
        "the landing state's text could not be read: it ends inside the string starting at byte 13");
}
#[test]
fn rit_every_public_writer_state_round_trips_with_reachable_zone_inputs() {
    for (zone, json_zone, zone_ref) in [("land", "land", Some("refs/wuji/squash/land")),
        ("a\"b\\c", r#"a\"b\\c"#, None), ("zone \"q\" \\ é", r#"zone \"q\" \\ é"#, None)] {
        let mut s = State::new(zone); s.write_via_land(); let expected = s.text(json_zone);
        assert_eq!(fs::read(&s.path).unwrap(), expected.as_bytes()); s.assert_public_read(&expected, zone_ref);
    }
}
