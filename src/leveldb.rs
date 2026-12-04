//! A small read-only LevelDB reader: enough to list what an Electron app keeps in its
//! classic-level database (Hydra's library) without opening it, so the app can keep running
//! and holding its lock. Reads the tables (`.ldb`/`.sst`, Snappy blocks included) and the
//! write-ahead logs (`.log`); the newest write of each key wins and deleted keys drop out.

use std::collections::BTreeMap;
use std::path::Path;

fn varint(b: &[u8], i: &mut usize) -> Option<u64> {
    let mut v = 0u64;
    for shift in (0..64).step_by(7) {
        let c = *b.get(*i)?;
        *i += 1;
        v |= u64::from(c & 0x7f) << shift;
        if c & 0x80 == 0 {
            return Some(v);
        }
    }
    None
}

fn le(b: &[u8], at: usize, n: usize) -> Option<u64> {
    let s = b.get(at..at + n)?;
    Some(s.iter().rev().fold(0u64, |v, c| (v << 8) | u64::from(*c)))
}

/// Raw Snappy (no framing), as LevelDB compresses its blocks.
pub fn snappy(b: &[u8]) -> Option<Vec<u8>> {
    let mut i = 0;
    let len = varint(b, &mut i)? as usize;
    if len > 256 << 20 {
        return None;
    }
    let mut out: Vec<u8> = Vec::with_capacity(len);
    while i < b.len() {
        let tag = b[i];
        i += 1;
        let (n, off) = match tag & 3 {
            0 => {
                let mut n = usize::from(tag >> 2);
                if n >= 60 {
                    let k = n - 59;
                    n = le(b, i, k)? as usize;
                    i += k;
                }
                let lit = b.get(i..i.checked_add(n + 1)?)?;
                out.extend_from_slice(lit);
                i += n + 1;
                continue;
            }
            1 => {
                let off = (usize::from(tag >> 5) << 8) | usize::from(*b.get(i)?);
                i += 1;
                (usize::from((tag >> 2) & 7) + 4, off)
            }
            2 => {
                let off = le(b, i, 2)? as usize;
                i += 2;
                (usize::from(tag >> 2) + 1, off)
            }
            _ => {
                let off = le(b, i, 4)? as usize;
                i += 4;
                (usize::from(tag >> 2) + 1, off)
            }
        };
        if off == 0 || off > out.len() {
            return None;
        }
        let start = out.len() - off;
        for k in 0..n {
            let c = out[start + k];
            out.push(c);
        }
    }
    (out.len() == len).then_some(out)
}

/// (key, sequence, value; None = deleted)
type Write = (Vec<u8>, u64, Option<Vec<u8>>);

/// The entries of a table block: (key, value).
fn block_entries(b: &[u8]) -> Vec<(Vec<u8>, Vec<u8>)> {
    let mut v = vec![];
    let Some(restarts) = b.len().checked_sub(4).and_then(|e| le(b, e, 4)) else {
        return v;
    };
    let Some(end) = (b.len() - 4).checked_sub(restarts as usize * 4) else {
        return v;
    };
    let (mut i, mut key) = (0usize, Vec::new());
    while i < end {
        let (Some(shared), Some(own), Some(vlen)) =
            (varint(b, &mut i), varint(b, &mut i), varint(b, &mut i))
        else {
            break;
        };
        let (shared, own, vlen) = (shared as usize, own as usize, vlen as usize);
        let (Some(delta), Some(value)) = (b.get(i..i + own), b.get(i + own..i + own + vlen)) else {
            break;
        };
        if shared > key.len() {
            break;
        }
        key.truncate(shared);
        key.extend_from_slice(delta);
        v.push((key.clone(), value.to_vec()));
        i += own + vlen;
    }
    v
}

fn read_block(f: &[u8], handle: &[u8]) -> Option<Vec<u8>> {
    let mut i = 0;
    let off = varint(handle, &mut i)? as usize;
    let size = varint(handle, &mut i)? as usize;
    let data = f.get(off..off.checked_add(size)?)?;
    match f.get(off + size)? {
        0 => Some(data.to_vec()),
        1 => snappy(data),
        _ => None,
    }
}

fn split_internal(k: &[u8]) -> Option<(Vec<u8>, u64, bool)> {
    let n = k.len().checked_sub(8)?;
    let tail = le(k, n, 8)?;
    Some((k[..n].to_vec(), tail >> 8, tail & 0xff == 1))
}

fn table(f: &[u8], out: &mut Vec<Write>) {
    let Some(foot) = f.len().checked_sub(48) else {
        return;
    };
    if le(f, f.len() - 8, 8) != Some(0xdb47_7524_8b80_fb57) {
        return;
    }
    let mut i = foot;
    let (Some(_), Some(_)) = (varint(f, &mut i), varint(f, &mut i)) else {
        return;
    };
    let start = i;
    let (Some(_), Some(_)) = (varint(f, &mut i), varint(f, &mut i)) else {
        return;
    };
    let Some(index) = read_block(f, &f[start..i]) else {
        return;
    };
    for (_, handle) in block_entries(&index) {
        let Some(data) = read_block(f, &handle) else {
            continue;
        };
        for (k, v) in block_entries(&data) {
            if let Some((key, seq, live)) = split_internal(&k) {
                out.push((key, seq, live.then_some(v)));
            }
        }
    }
}

fn batch(r: &[u8], out: &mut Vec<Write>) {
    let (Some(mut seq), Some(count)) = (le(r, 0, 8), le(r, 8, 4)) else {
        return;
    };
    let mut i = 12;
    for _ in 0..count {
        let Some(&tag) = r.get(i) else { return };
        i += 1;
        let Some(klen) = varint(r, &mut i) else {
            return;
        };
        let Some(key) = r.get(i..i + klen as usize) else {
            return;
        };
        i += klen as usize;
        let value = if tag == 1 {
            let Some(vlen) = varint(r, &mut i) else {
                return;
            };
            let Some(v) = r.get(i..i + vlen as usize) else {
                return;
            };
            i += vlen as usize;
            Some(v.to_vec())
        } else {
            None
        };
        out.push((key.to_vec(), seq, value));
        seq += 1;
    }
}

fn log(f: &[u8], out: &mut Vec<Write>) {
    const BLOCK: usize = 32 * 1024;
    let (mut i, mut rec) = (0usize, Vec::new());
    while i + 7 <= f.len() {
        let left = BLOCK - i % BLOCK;
        if left < 7 {
            i += left;
            continue;
        }
        let (Some(len), Some(&kind)) = (le(f, i + 4, 2), f.get(i + 6)) else {
            break;
        };
        let Some(data) = f.get(i + 7..i + 7 + len as usize) else {
            break;
        };
        i += 7 + len as usize;
        match kind {
            1 => batch(data, out),
            2 => rec = data.to_vec(),
            3 => rec.extend_from_slice(data),
            4 => {
                rec.extend_from_slice(data);
                batch(&rec, out);
                rec.clear();
            }
            _ => {}
        }
    }
}

/// Every live key of the database in `dir`, read from its files without opening it.
pub fn read_all(dir: &Path) -> BTreeMap<Vec<u8>, Vec<u8>> {
    let mut writes: Vec<Write> = vec![];
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let p = e.path();
        let ext = p.extension().and_then(|x| x.to_str()).unwrap_or("");
        if !matches!(ext, "ldb" | "sst" | "log") {
            continue;
        }
        let Ok(f) = std::fs::read(&p) else { continue };
        if ext == "log" {
            log(&f, &mut writes);
        } else {
            table(&f, &mut writes);
        }
    }
    let mut newest: BTreeMap<Vec<u8>, (u64, Option<Vec<u8>>)> = BTreeMap::new();
    for (k, seq, v) in writes {
        match newest.get(&k) {
            Some((s, _)) if *s >= seq => {}
            _ => {
                newest.insert(k, (seq, v));
            }
        }
    }
    newest
        .into_iter()
        .filter_map(|(k, (_, v))| Some((k, v?)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn snappy_literals_and_copies() {
        // "abcabcabcabc": literal "abc", then a copy of 9 bytes at offset 3
        let c = [12u8, 0b0000_1000, b'a', b'b', b'c', (9 - 1) << 2 | 2, 3, 0];
        assert_eq!(snappy(&c).unwrap(), b"abcabcabcabc");
        assert!(snappy(&[5, 0, b'a']).is_none());
    }

    fn put_varint(v: &mut Vec<u8>, mut n: u64) {
        while n >= 0x80 {
            v.push((n as u8) | 0x80);
            n >>= 7;
        }
        v.push(n as u8);
    }

    fn batch_bytes(seq: u64, ops: &[(&[u8], Option<&[u8]>)]) -> Vec<u8> {
        let mut r = seq.to_le_bytes().to_vec();
        r.extend((ops.len() as u32).to_le_bytes());
        for (k, v) in ops {
            r.push(u8::from(v.is_some()));
            put_varint(&mut r, k.len() as u64);
            r.extend_from_slice(k);
            if let Some(v) = v {
                put_varint(&mut r, v.len() as u64);
                r.extend_from_slice(v);
            }
        }
        r
    }

    fn record(data: &[u8]) -> Vec<u8> {
        let mut r = vec![0, 0, 0, 0];
        r.extend((data.len() as u16).to_le_bytes());
        r.push(1);
        r.extend_from_slice(data);
        r
    }

    fn block(entries: &[(Vec<u8>, Vec<u8>)]) -> Vec<u8> {
        let mut b = vec![];
        for (k, v) in entries {
            put_varint(&mut b, 0);
            put_varint(&mut b, k.len() as u64);
            put_varint(&mut b, v.len() as u64);
            b.extend_from_slice(k);
            b.extend_from_slice(v);
        }
        b.extend(0u32.to_le_bytes());
        b.extend(1u32.to_le_bytes());
        b
    }

    fn ikey(k: &[u8], seq: u64, live: bool) -> Vec<u8> {
        let mut v = k.to_vec();
        v.extend(((seq << 8) | u64::from(live)).to_le_bytes());
        v
    }

    #[test]
    fn newest_write_wins_across_table_and_log() {
        let dir = std::env::temp_dir().join(format!("np-leveldb-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        // table: a=1 (seq 1), b=2 (seq 2), c=3 (seq 3)
        let data = block(&[
            (ikey(b"a", 1, true), b"1".to_vec()),
            (ikey(b"b", 2, true), b"2".to_vec()),
            (ikey(b"c", 3, true), b"3".to_vec()),
        ]);
        let mut f = data.clone();
        f.extend([0, 0, 0, 0, 0]); // type none + crc
        let mut handle = vec![];
        put_varint(&mut handle, 0);
        put_varint(&mut handle, data.len() as u64);
        let index = block(&[(ikey(b"c", 3, true), handle)]);
        let index_off = f.len();
        f.extend(&index);
        f.extend([0, 0, 0, 0, 0]);
        let mut foot = vec![];
        put_varint(&mut foot, 0);
        put_varint(&mut foot, 0);
        put_varint(&mut foot, index_off as u64);
        put_varint(&mut foot, index.len() as u64);
        foot.resize(40, 0);
        foot.extend(0xdb47_7524_8b80_fb57u64.to_le_bytes());
        f.extend(foot);
        std::fs::write(dir.join("000005.ldb"), f).unwrap();
        // log: b changed, c deleted
        let mut l = record(&batch_bytes(10, &[(b"b", Some(b"22")), (b"c", None)]));
        l.extend(record(&batch_bytes(12, &[(b"d", Some(b"4"))])));
        std::fs::write(dir.join("000006.log"), l).unwrap();
        let all = read_all(&dir);
        let got: Vec<(&[u8], &[u8])> = all
            .iter()
            .map(|(k, v)| (k.as_slice(), v.as_slice()))
            .collect();
        assert_eq!(
            got,
            vec![
                (&b"a"[..], &b"1"[..]),
                (&b"b"[..], &b"22"[..]),
                (&b"d"[..], &b"4"[..])
            ]
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
