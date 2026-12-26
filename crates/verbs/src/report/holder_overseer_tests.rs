// codechi:test zut
use super::Holder;

#[test]
fn overseer_names_the_holder() {
    for (holder, words) in [
        (Holder::Request, "the zone's coordinator"),
        (Holder::Checkout, "whoever made this checkout"),
    ] {
        assert_eq!(holder.overseer(), words, "{holder:?}");
    }
}
