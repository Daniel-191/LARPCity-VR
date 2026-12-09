//! Minimal, read-only PE export-table reader. It never loads or runs the image.

fn u16_at(d: &[u8], o: usize) -> Option<u16> {
    d.get(o..o + 2).map(|b| u16::from_le_bytes([b[0], b[1]]))
}

fn u32_at(d: &[u8], o: usize) -> Option<u32> {
    d.get(o..o + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
}

/// Named exports of a PE32/PE32+ image, or `None` when the bytes are not a PE image.
pub fn exports(d: &[u8]) -> Option<Vec<String>> {
    if d.get(0..2)? != b"MZ" {
        return None;
    }
    let pe = u32_at(d, 0x3c)? as usize;
    if d.get(pe..pe + 4)? != b"PE\0\0" {
        return None;
    }
    let sections = u16_at(d, pe + 6)? as usize;
    let opt_size = u16_at(d, pe + 20)? as usize;
    let opt = pe + 24;
    let dirs = opt + if u16_at(d, opt)? == 0x20b { 112 } else { 96 };
    let export_rva = u32_at(d, dirs)? as usize;
    if export_rva == 0 {
        return Some(Vec::new());
    }
    let table = opt + opt_size;
    let to_offset = |rva: usize| -> Option<usize> {
        (0..sections).find_map(|i| {
            let s = table + 40 * i;
            let vsize = u32_at(d, s + 8)? as usize;
            let va = u32_at(d, s + 12)? as usize;
            let rsize = u32_at(d, s + 16)? as usize;
            let raw = u32_at(d, s + 20)? as usize;
            (rva >= va && rva < va + vsize.max(rsize)).then(|| rva - va + raw)
        })
    };
    let dir = to_offset(export_rva)?;
    let count = u32_at(d, dir + 24)? as usize;
    let names = to_offset(u32_at(d, dir + 32)? as usize)?;
    let mut out = Vec::with_capacity(count);
    for i in 0..count.min(65_536) {
        let p = to_offset(u32_at(d, names + 4 * i)? as usize)?;
        let end = p + d.get(p..)?.iter().position(|&b| b == 0)?;
        out.push(String::from_utf8_lossy(&d[p..end]).into_owned());
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_non_pe() {
        assert_eq!(exports(b"not a pe image"), None);
    }

    #[cfg(windows)]
    #[test]
    fn reads_a_system_dll() {
        let root = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
        let d = std::fs::read(format!(r"{root}\System32\kernel32.dll")).unwrap();
        let names = exports(&d).unwrap();
        assert!(names.iter().any(|n| n == "CreateFileW"));
    }
}
