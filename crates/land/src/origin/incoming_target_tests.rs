// codechi:test zut
use super::incoming_target;
use wuji_types::Oid;

#[test]
fn incoming_target_rows() {
    let new = Oid::parse("1111111111111111111111111111111111111111").unwrap();
    let member = "2222222222222222222222222222222222222222";
    let prefix = format!("refs/wuji/incoming/{new}/evidence");
    for (incoming, expected) in [
        (format!("{prefix}/check"), Some(format!("refs/wuji/evidence/{new}/check"))),
        (format!("{prefix}/{member}/check"), Some(format!("refs/wuji/evidence/{member}/check"))),
        (format!("{prefix}/Bad"), None),
        (format!("{prefix}/{member}/Bad"), None),
        (format!("{prefix}/bad-id/check"), None),
        (format!("{prefix}/{member}/deep/check"), None),
        (format!("refs/wuji/incoming/{member}/evidence/check"), None),
        (format!("refs/wuji/incoming/{new}/commit"), None),
    ] {
        assert_eq!(incoming_target(&new, &incoming), expected, "{incoming}");
    }
}
