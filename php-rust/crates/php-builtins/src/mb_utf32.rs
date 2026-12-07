//! UTF-32 / UCS-4 for mbstring and iconv (nette's Strings::reverse goes
//! through `iconv('UTF-8', 'UTF-32BE', …)`).

/// Byte order of a UTF-32 codec: the generic "UTF-32"/"UCS-4" decode a
/// leading BOM (default big-endian) and encode big-endian without one.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Order {
    Be,
    Le,
    Bom,
}

/// `(order, canonical name)` for a UTF-32 / UCS-4 label.
pub(crate) fn label(n: &[u8]) -> Option<(Order, &'static str)> {
    use Order::*;
    const T: &[(&str, Order)] = &[("UTF-32", Bom), ("UTF-32BE", Be), ("UTF-32LE", Le), ("UCS-4", Bom), ("UCS-4BE", Be), ("UCS-4LE", Le)];
    T.iter().find(|(l, _)| n.eq_ignore_ascii_case(l.as_bytes())).map(|&(l, o)| (o, l))
}

fn units(bytes: &[u8], order: Order) -> (bool, &[u8]) {
    match (order, bytes) {
        (Order::Bom, [0, 0, 0xFE, 0xFF, rest @ ..]) => (true, rest),
        (Order::Bom, [0xFF, 0xFE, 0, 0, rest @ ..]) => (false, rest),
        (o, b) => (o != Order::Le, b),
    }
}

/// Code units → chars; an invalid unit (surrogate, > U+10FFFF, short tail)
/// becomes mbstring's substitute character.
pub(crate) fn decode(bytes: &[u8], order: Order) -> String {
    let (be, body) = units(bytes, order);
    let mut out = String::with_capacity(body.len() / 4);
    for c in body.chunks(4) {
        let w = match (c.len(), be) {
            (4, true) => u32::from_be_bytes([c[0], c[1], c[2], c[3]]),
            (4, false) => u32::from_le_bytes([c[0], c[1], c[2], c[3]]),
            _ => u32::MAX,
        };
        match char::from_u32(w) {
            Some(ch) => out.push(ch),
            None => crate::mbstring::push_subst_decode(&mut out),
        }
    }
    out
}

/// mb_check_encoding: whole units, each a valid scalar value.
pub(crate) fn valid(bytes: &[u8], order: Order) -> bool {
    let (be, body) = units(bytes, order);
    body.len().is_multiple_of(4)
        && body.chunks_exact(4).all(|c| {
            char::from_u32(if be { u32::from_be_bytes([c[0], c[1], c[2], c[3]]) } else { u32::from_le_bytes([c[0], c[1], c[2], c[3]]) }).is_some()
        })
}

/// One char as 4 bytes.
pub(crate) fn encode(c: char, order: Order) -> [u8; 4] {
    if order == Order::Le { (c as u32).to_le_bytes() } else { (c as u32).to_be_bytes() }
}
