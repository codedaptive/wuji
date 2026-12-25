use crate::wild::Wild;

pub(crate) fn star_arm(answer: Wild, match_slash: bool, at_slash: bool) -> Option<Wild> {
    match answer {
        Wild::NoMatch if !match_slash && at_slash => Some(Wild::AbortToStarStar),
        Wild::NoMatch => None,
        Wild::AbortToStarStar if match_slash => None,
        other => Some(other),
    }
}
