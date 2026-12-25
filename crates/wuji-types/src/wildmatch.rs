use crate::star_arm::star_arm;
use crate::wild::Wild;

type Class = (&'static [u8], fn(&u8) -> bool);
const CLASSES: [Class; 12] = [
    (b"alnum", u8::is_ascii_alphanumeric),
    (b"alpha", u8::is_ascii_alphabetic),
    (b"blank", |c| matches!(c, b' ' | b'\t')),
    (b"cntrl", u8::is_ascii_control),
    (b"digit", u8::is_ascii_digit),
    (b"graph", u8::is_ascii_graphic),
    (b"lower", u8::is_ascii_lowercase),
    (b"print", |c| matches!(c, b' '..=b'~')),
    (b"punct", u8::is_ascii_punctuation),
    (b"space", |c| matches!(c, b' ' | b'\t' | b'\n' | b'\r')),
    (b"upper", u8::is_ascii_uppercase),
    (b"xdigit", u8::is_ascii_hexdigit),
];

pub fn wildmatch(pattern: &[u8], text: &[u8], pathname: bool) -> bool {
    dowild(pattern, text, pathname) == Wild::Match
}

fn dowild(p: &[u8], t: &[u8], pathname: bool) -> Wild {
    let (mut pi, mut ti) = (0, 0);
    while let Some(&p_ch) = p.get(pi) {
        if p_ch == b'*' {
            return star(p, pi, &t[ti..], pathname);
        }
        let Some(&t_ch) = t.get(ti) else { return Wild::AbortAll };
        match step(p, pi, t_ch, pathname) {
            Ok(n) => pi += n,
            Err(w) => return w,
        }
        ti += 1;
    }
    answer(ti == t.len())
}

fn step(p: &[u8], pi: usize, t_ch: u8, pathname: bool) -> Result<usize, Wild> {
    match p[pi] {
        b'\\' => (p.get(pi + 1) == Some(&t_ch)).then_some(2).ok_or(Wild::NoMatch),
        b'?' => (!pathname || t_ch != b'/').then_some(1).ok_or(Wild::NoMatch),
        b'[' => bracket(&p[pi + 1..], t_ch, pathname).map(|close| close + 2),
        p_ch => (p_ch == t_ch).then_some(1).ok_or(Wild::NoMatch),
    }
}

fn answer(matched: bool) -> Wild {
    if matched { Wild::Match } else { Wild::NoMatch }
}

fn star(p: &[u8], pi: usize, t: &[u8], pathname: bool) -> Wild {
    let end = pi + p[pi..].iter().take_while(|&&c| c == b'*').count();
    let rest = &p[end..];
    let alone = pathname && stands_alone(p, pi, end);
    let match_slash = !pathname || alone;
    if alone && rest.first() == Some(&b'/') && dowild(&rest[1..], t, pathname) == Wild::Match {
        return Wild::Match;
    }
    let Some(&next) = rest.first() else { return answer(match_slash || !t.contains(&b'/')) };
    if !match_slash && next == b'/' {
        return t.iter().position(|&c| c == b'/').map_or(Wild::NoMatch, |slash| dowild(rest, &t[slash..], pathname));
    }
    (0..t.len())
        .find_map(|ti| star_arm(dowild(rest, &t[ti..], pathname), match_slash, t[ti] == b'/'))
        .unwrap_or(Wild::AbortAll)
}

fn stands_alone(p: &[u8], pi: usize, end: usize) -> bool {
    let after = &p[end..];
    end - pi > 1
        && (pi == 0 || p[pi - 1] == b'/')
        && (after.is_empty() || after[0] == b'/' || after.starts_with(b"\\/"))
}

fn bracket(p: &[u8], t_ch: u8, pathname: bool) -> Result<usize, Wild> {
    let negated = matches!(p.first(), Some(b'!' | b'^'));
    let mut i = usize::from(negated);
    let (mut prev, mut matched) = (None, false);
    loop {
        let (hit, item_prev, next) = bracket_item(p, i, t_ch, prev)?;
        matched |= hit;
        prev = item_prev;
        i = next;
        if *p.get(i).ok_or(Wild::AbortAll)? == b']' {
            break;
        }
    }
    if matched == negated || (pathname && t_ch == b'/') { Err(Wild::NoMatch) } else { Ok(i) }
}

fn bracket_item(p: &[u8], i: usize, t_ch: u8, prev: Option<u8>) -> Result<(bool, Option<u8>, usize), Wild> {
    let item = *p.get(i).ok_or(Wild::AbortAll)?;
    let next = p.get(i + 1).copied();
    match item {
        b'\\' => {
            let lit = next.ok_or(Wild::AbortAll)?;
            Ok((t_ch == lit, Some(lit), i + 2))
        }
        b'-' if prev.is_some() && next.is_some_and(|c| c != b']') => {
            let (hi, last) = match next {
                Some(b'\\') => (*p.get(i + 2).ok_or(Wild::AbortAll)?, i + 2),
                _ => (p[i + 1], i + 1),
            };
            Ok((prev.is_some_and(|lo| (lo..=hi).contains(&t_ch)), None, last + 1))
        }
        b'[' if next == Some(b':') => class_item(p, i, t_ch),
        _ => Ok((t_ch == item, Some(item), i + 1)),
    }
}

fn class_item(p: &[u8], i: usize, t_ch: u8) -> Result<(bool, Option<u8>, usize), Wild> {
    let start = i + 2;
    let close = start + p[start..].iter().position(|&c| c == b']').ok_or(Wild::AbortAll)?;
    if close == start || p[close - 1] != b':' {
        return Ok((t_ch == b'[', Some(b'['), i + 1));
    }
    let name = &p[start..close - 1];
    let (_, test) = CLASSES.iter().find(|(known, _)| *known == name).ok_or(Wild::AbortAll)?;
    Ok((test(&t_ch), None, close + 1))
}
