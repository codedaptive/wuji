use std::io::{self, Read, Seek, SeekFrom};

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
