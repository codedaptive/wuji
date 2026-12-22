// codechi:test zut

use super::ChangeId;

#[test]
fn prints_the_32_chars() {
    let id = ChangeId::parse("kzlymxnwovpuqtrssrtqupvowxnymlzk").unwrap();
    assert_eq!(format!("<{id}>"), "<kzlymxnwovpuqtrssrtqupvowxnymlzk>");
}
