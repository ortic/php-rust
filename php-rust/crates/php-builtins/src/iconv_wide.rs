//! iconv()'s UTF-16/UCS-2/UTF-32/UCS-4 the way glibc does them (php's iconv
//! links glibc on Linux): bare "UTF-16"/"UTF-32" write a BOM and little-endian
//! units; when reading, they honour a BOM and otherwise default to
//! little-endian. "UCS-2" is little-endian
//! and "UCS-4" big-endian, without BOMs; the BE/LE names are fixed.

pub(crate) struct Wide {
    unit: usize,
    be: bool,
    bom: bool,
    dec_be: bool,
}

pub(crate) enum DecodeErr {
    Illegal,
    Incomplete,
}

pub(crate) fn wide(label: &[u8]) -> Option<Wide> {
    let l = label.trim_ascii().to_ascii_uppercase();
    let w = |unit, be, bom, dec_be| Some(Wide { unit, be, bom, dec_be });
    match l.as_slice() {
        b"UTF-16" => w(2, false, true, false),
        b"UTF-16BE" | b"UCS-2BE" => w(2, true, false, true),
        b"UTF-16LE" | b"UCS-2LE" | b"UCS-2" => w(2, false, false, false),
        b"UTF-32" => w(4, false, true, false),
        b"UTF-32BE" | b"UCS-4BE" | b"UCS-4" => w(4, true, false, true),
        b"UTF-32LE" | b"UCS-4LE" => w(4, false, false, false),
        _ => None,
    }
}

fn unit(c: &[u8], be: bool) -> u32 {
    match (c.len(), be) {
        (2, true) => u16::from_be_bytes([c[0], c[1]]) as u32,
        (2, false) => u16::from_le_bytes([c[0], c[1]]) as u32,
        (_, true) => u32::from_be_bytes([c[0], c[1], c[2], c[3]]),
        (_, false) => u32::from_le_bytes([c[0], c[1], c[2], c[3]]),
    }
}

impl Wide {
    pub(crate) fn encode(&self, s: &str) -> Vec<u8> {
        let mut out = Vec::with_capacity(s.len() * self.unit + 4);
        let mut put = |u: u32| match (self.unit, self.be) {
            (2, true) => out.extend_from_slice(&(u as u16).to_be_bytes()),
            (2, false) => out.extend_from_slice(&(u as u16).to_le_bytes()),
            (_, true) => out.extend_from_slice(&u.to_be_bytes()),
            (_, false) => out.extend_from_slice(&u.to_le_bytes()),
        };
        if self.bom && !s.is_empty() {
            put(0xFEFF);
        }
        for c in s.chars() {
            if self.unit == 4 {
                put(c as u32);
            } else {
                let mut b = [0u16; 2];
                c.encode_utf16(&mut b).iter().for_each(|&u| put(u as u32));
            }
        }
        out
    }

    pub(crate) fn decode(&self, bytes: &[u8]) -> Result<String, DecodeErr> {
        let mut be = self.dec_be;
        let mut body = bytes;
        if self.bom && body.len() >= self.unit {
            match unit(&body[..self.unit], true) {
                0xFEFF => { be = true; body = &body[self.unit..]; }
                0xFFFE | 0xFFFE_0000 => { be = false; body = &body[self.unit..]; }
                _ => {}
            }
        }
        let units: Vec<u32> = body.chunks_exact(self.unit).map(|c| unit(c, be)).collect();
        let mut out = String::with_capacity(units.len());
        if self.unit == 4 {
            for u in units {
                out.push(char::from_u32(u).ok_or(DecodeErr::Illegal)?);
            }
        } else {
            for r in char::decode_utf16(units.iter().map(|&u| u as u16)) {
                out.push(r.map_err(|_| DecodeErr::Illegal)?);
            }
        }
        if !body.len().is_multiple_of(self.unit) {
            return Err(DecodeErr::Incomplete);
        }
        Ok(out)
    }
}
