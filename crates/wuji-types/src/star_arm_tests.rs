// codechi:test zut
use crate::star_arm::star_arm;
use crate::wild::Wild;

#[test]
fn star_arm_rows() {
    for (answer, match_slash, at_slash, expected) in [
        (Wild::NoMatch, false, true, Some(Wild::AbortToStarStar)),
        (Wild::NoMatch, false, false, None),
        (Wild::NoMatch, true, true, None),
        (Wild::AbortToStarStar, true, true, None),
        (Wild::AbortToStarStar, true, false, None),
        (Wild::AbortToStarStar, false, false, Some(Wild::AbortToStarStar)),
        (Wild::Match, false, false, Some(Wild::Match)),
        (Wild::Match, false, true, Some(Wild::Match)),
        (Wild::Match, true, false, Some(Wild::Match)),
        (Wild::Match, true, true, Some(Wild::Match)),
        (Wild::AbortAll, true, false, Some(Wild::AbortAll)),
    ] {
        assert_eq!(
            star_arm(answer, match_slash, at_slash),
            expected,
            "answer {answer:?}, match_slash {match_slash}, at_slash {at_slash}"
        );
    }
}
