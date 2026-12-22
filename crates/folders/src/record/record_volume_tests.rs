// codechi:test zit
use super::record_volume::record_volume;
use super::RecordJsonValue;

#[test]
fn record_volume_cases() {
    let s = |text: &str| Some(RecordJsonValue::String(text.to_string()));
    for (name, slot, expected) in [
        ("absent", None, Ok(None)),
        ("zero", s("0"), Ok(Some(0))),
        ("plain", s("16777232"), Ok(Some(16777232))),
        ("u64 max", s("18446744073709551615"), Ok(Some(18446744073709551615))),
        ("empty", s(""), Err(r#"volume "" is not a decimal number from 0 to 18446744073709551615 with no leading zero"#)),
        ("plus sign", s("+1"), Err(r#"volume "+1" is not a decimal number from 0 to 18446744073709551615 with no leading zero"#)),
        ("leading zero", s("07"), Err(r#"volume "07" is not a decimal number from 0 to 18446744073709551615 with no leading zero"#)),
        ("over u64", s("18446744073709551616"), Err(r#"volume "18446744073709551616" is not a decimal number from 0 to 18446744073709551615 with no leading zero"#)),
        ("null", Some(RecordJsonValue::Null), Err("volume is not a string")),
        ("array", Some(RecordJsonValue::Strings(vec!["1".into()])), Err("volume is not a string")),
    ] {
        assert_eq!(record_volume(slot), expected.map_err(str::to_string), "{name}");
    }
}
