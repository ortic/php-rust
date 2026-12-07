//! Possessive counted repetition: PCRE reads `X{n,m}+` as "X{n,m}, never
//! giving back" (symfony/polyfill's NumberFormatter: `\d{1,3}+`), but
//! fancy-regex parses the trailing `+` as a second repetition,
//! `(?:X{n,m})+`, which matches far more. Rewritten to the atomic group
//! `(?>X{n,m})`, which is what the possessive form means.

/// The rewritten pattern, or `None` when no `{n,m}+` occurs.
pub(crate) fn rewrite(p: &str) -> Option<String> {
    if !p.contains("}+") {
        return None;
    }
    let b = p.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(p.len() + 8);
    let mut groups: Vec<usize> = Vec::new();
    // Start (in `out`) of the last complete atom, if a quantifier may follow.
    let mut atom: Option<usize> = None;
    let (mut i, mut changed) = (0, false);
    while i < b.len() {
        let c = b[i];
        match c {
            b'\\' => {
                let s = out.len();
                let mut e = (i + 2).min(b.len());
                if matches!(b.get(i + 1), Some(b'x' | b'p' | b'P' | b'N' | b'g' | b'k' | b'o')) {
                    if let Some(&open @ (b'{' | b'<' | b'\'')) = b.get(i + 2) {
                        let close = match open { b'{' => b'}', b'<' => b'>', _ => b'\'' };
                        if let Some(k) = b[i + 3..].iter().position(|&x| x == close) {
                            e = i + 3 + k + 1;
                        }
                    }
                }
                out.extend_from_slice(&b[i..e]);
                atom = Some(s);
                i = e;
            }
            b'[' => {
                let s = i;
                i += 1;
                if b.get(i) == Some(&b'^') {
                    i += 1;
                }
                if b.get(i) == Some(&b']') {
                    i += 1;
                }
                while i < b.len() && b[i] != b']' {
                    i += if b[i] == b'\\' {
                        2
                    } else if b[i] == b'[' && b.get(i + 1) == Some(&b':') {
                        b[i + 2..].windows(2).position(|w| w == b":]").map_or(1, |k| k + 4)
                    } else {
                        1
                    };
                }
                i = (i + 1).min(b.len());
                atom = Some(out.len());
                out.extend_from_slice(&b[s..i]);
            }
            b'(' => {
                groups.push(out.len());
                out.push(c);
                atom = None;
                i += 1;
            }
            b')' => {
                out.push(c);
                atom = groups.pop();
                i += 1;
            }
            b'{' => {
                let close = b[i..].iter().position(|&x| x == b'}').map(|k| i + k);
                let valid = close.is_some_and(|e| {
                    let inner = &b[i + 1..e];
                    !inner.is_empty()
                        && inner[0].is_ascii_digit()
                        && inner.iter().all(|x| x.is_ascii_digit() || *x == b',')
                        && inner.iter().filter(|&&x| x == b',').count() <= 1
                });
                match (valid, close, atom) {
                    (true, Some(e), Some(s)) if b.get(e + 1) == Some(&b'+') => {
                        let body = out.split_off(s);
                        out.extend_from_slice(b"(?>");
                        out.extend_from_slice(&body);
                        out.extend_from_slice(&b[i..=e]);
                        out.push(b')');
                        i = e + 2;
                        changed = true;
                        atom = None;
                    }
                    (true, Some(e), _) => {
                        out.extend_from_slice(&b[i..=e]);
                        i = e + 1;
                        atom = None;
                    }
                    _ => {
                        atom = Some(out.len());
                        out.push(c);
                        i += 1;
                    }
                }
            }
            b'*' | b'+' | b'?' | b'|' | b'^' | b'$' => {
                out.push(c);
                atom = None;
                i += 1;
            }
            _ => {
                // One (possibly multi-byte UTF-8) literal character.
                let len = std::str::from_utf8(&b[i..]).ok().and_then(|t| t.chars().next()).map_or(1, char::len_utf8);
                atom = Some(out.len());
                out.extend_from_slice(&b[i..i + len]);
                i += len;
            }
        }
    }
    if changed { String::from_utf8(out).ok() } else { None }
}

#[cfg(test)]
mod tests {
    use super::rewrite;

    #[test]
    fn possessive_counted_repetition() {
        assert_eq!(rewrite(r"^\d{1,3}+,").as_deref(), Some(r"^(?>\d{1,3}),"));
        assert_eq!(rewrite(r"(?:ab){2}+c").as_deref(), Some(r"(?>(?:ab){2})c"));
        assert_eq!(rewrite(r"[a-z]{3,}+x\{1}+").as_deref(), Some(r"(?>[a-z]{3,})x\{1}+"));
        assert_eq!(rewrite(r"\x{41}{2}+é{1}+").as_deref(), Some(r"(?>\x{41}{2})(?>é{1})"));
        assert_eq!(rewrite(r"a{1,3}b+"), None);
        assert_eq!(rewrite(r"a{x}+"), None);
    }
}
