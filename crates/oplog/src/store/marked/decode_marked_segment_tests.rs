// codechi:test zit
use super::{decode_marked_segment::decode_marked_segment, encode_marked_record, MarkedRecord};
use crate::store::{LineError, OpPhase, OpRecord};

#[test]
fn decode_marked_segment_cases() {
    let record = OpRecord {
        op_id: "op-1".into(), key: "key".into(), kind: "push".into(), actor: "a".into(),
        reason: "test".into(), at: 1, phase: OpPhase::Intent, moves: vec![], result: None,
    };
    let values = vec![("name".into(), "value".into())];
    let encoded = encode_marked_record(&record, &values, Some("origin"));
    let mut cut_utf8 = encoded.as_bytes()[..encoded.len() - 1].to_vec();
    cut_utf8.push(0xc3);
    let cases = vec![
        ("marked", encoded.into_bytes(), Ok(MarkedRecord { record, values, remote: Some("origin".into()) })),
        ("torn json", b"{\"op_id\":\"torn".to_vec(), Err(LineError::Torn)),
        ("torn utf8", cut_utf8, Err(LineError::Torn)),
        ("invalid utf8", b"\xff{}".to_vec(), Err(LineError::Malformed("not UTF-8 at byte 0".into()))),
    ];
    for (name, bytes, expected) in cases {
        assert_eq!(decode_marked_segment(&bytes), expected, "{name}");
    }
    assert!(matches!(decode_marked_segment(b"nope"), Err(LineError::Malformed(_))));
}
