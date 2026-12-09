//! A seekable byte source's '\n'-separated lines, last first, read backwards in chunks.
//! lines_from_end_tests covers it (splitting at chunk sizes 1 to 8 and 64, lazy reading, seek and read errors);
//! tests/oplog/open_intent_tail.rs covers it on a real log file through open_intent.

use std::io::{self, Read, Seek, SeekFrom};

/// Each non-empty '\n'-separated segment of `reader`, last first, without its '\n'. Reads backwards from the
/// end, at most `chunk` bytes per read (a `chunk` of 0 reads 1), only when the next line needs them: no
/// chunk lying wholly before the earliest line taken is read. Holds one chunk plus the line being assembled. A seek or
/// read error is yielded as Err and ends the lines.
pub(crate) fn lines_from_end<R: Read + Seek>(
    mut reader: R,
    chunk: usize,
) -> impl Iterator<Item = io::Result<Vec<u8>>> {
    let chunk = chunk.max(1);
    let mut unread: Option<u64> = None;
    let mut held = Vec::new();
    let mut ended = false;
    std::iter::from_fn(move || {
        if ended {
            return None;
        }
        let step = next_line(&mut reader, chunk, &mut unread, &mut held);
        ended = !matches!(step, Some(Ok(_)));
        step
    })
}

/// The next line back. `unread` is where the bytes not yet read end (None: the end is not found yet);
/// `held` holds the bytes read but not yet yielded, in file order.
fn next_line<R: Read + Seek>(
    reader: &mut R,
    chunk: usize,
    unread: &mut Option<u64>,
    held: &mut Vec<u8>,
) -> Option<io::Result<Vec<u8>>> {
    loop {
        if let Some(cut) = held.iter().rposition(|b| *b == b'\n') {
            let line = held.split_off(cut + 1);
            held.truncate(cut);
            if !line.is_empty() {
                return Some(Ok(line));
            }
            continue;
        }
        let end = match *unread {
            Some(end) => end,
            None => match reader.seek(SeekFrom::End(0)) {
                Ok(len) => len,
                Err(e) => return Some(Err(e)),
            },
        };
        if end == 0 {
            return (!held.is_empty()).then(|| Ok(std::mem::take(held)));
        }
        match read_before(reader, end, chunk, held) {
            Ok(start) => *unread = Some(start),
            Err(e) => return Some(Err(e)),
        }
    }
}

/// Reads up to `chunk` bytes ending at `end` and puts them in front of `held`; gives where they start.
fn read_before<R: Read + Seek>(
    reader: &mut R,
    end: u64,
    chunk: usize,
    held: &mut Vec<u8>,
) -> io::Result<u64> {
    let size = usize::try_from(end).map_or(chunk, |end| end.min(chunk));
    let start = end - size as u64;
    reader.seek(SeekFrom::Start(start))?;
    let mut bytes = vec![0; size];
    reader.read_exact(&mut bytes)?;
    bytes.append(held);
    *held = bytes;
    Ok(start)
}
