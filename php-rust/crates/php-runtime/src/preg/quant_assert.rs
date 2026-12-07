//! Quantified assertions: PCRE2 accepts a quantifier on a lookaround
//! (`(?!)++`, `(?=a)*`, symfony/polyfill's word-break pattern); both Rust
//! engines reject it. PCRE2 runs a quantified assertion at most once, and with
//! a zero minimum the rest of the match is tried with AND without it — for a
//! capture-free assertion that is the same as leaving it out. So: minimum 0
//! drops the assertion, minimum >= 1 keeps it once; the quantifier goes. A
//! quantified `(?:…)` holding nothing but assertions is zero-width too.

/// The rewritten pattern, or `None` when no assertion carries a quantifier
/// (one holding a capturing group is left alone, to fail as before).
pub(crate) fn rewrite(p: &str) -> Option<String> {
    let b = p.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(p.len());
    // Per open group: (start in `out`, is assertion, holds a capture).
    let mut stack: Vec<(usize, bool, bool)> = Vec::new();
    let (mut i, mut changed) = (0, false);
    while i < b.len() {
        match b[i] {
            b'\\' => {
                let e = (i + 2).min(b.len());
                out.extend_from_slice(&b[i..e]);
                i = e;
            }
            b'[' => {
                // Copy the class verbatim (a leading `]` or `^]` is literal).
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
                out.extend_from_slice(&b[s..i]);
            }
            b'(' => {
                let rest = &b[i + 1..];
                if rest.starts_with(b"?#") {
                    let e = rest.iter().position(|&c| c == b')').map_or(b.len(), |k| i + 2 + k);
                    out.extend_from_slice(&b[i..e]);
                    i = e;
                    continue;
                }
                let assertion = is_assertion(rest);
                let capture = !rest.starts_with(b"?")
                    || (rest.starts_with(b"?<") && !assertion)
                    || rest.starts_with(b"?P<")
                    || rest.starts_with(b"?'");
                if capture {
                    for g in stack.iter_mut() {
                        g.2 = true;
                    }
                }
                stack.push((out.len(), assertion || rest.starts_with(b"?:"), false));
                out.push(b'(');
                i += 1;
            }
            b')' => {
                out.push(b')');
                i += 1;
                let Some((start, assertion, captures)) = stack.pop() else { continue };
                if !assertion || captures {
                    continue;
                }
                // A `(?:…)` qualifies only when its body is all assertions.
                if out[start + 1..].starts_with(b"?:") && !only_assertions(&out[start + 3..out.len() - 1]) {
                    continue;
                }
                let Some((min, len)) = quantifier(&b[i..]) else { continue };
                if min == 0 {
                    out.truncate(start);
                }
                i += len;
                changed = true;
            }
            c => {
                out.push(c);
                i += 1;
            }
        }
    }
    if changed { String::from_utf8(out).ok() } else { None }
}

fn is_assertion(rest: &[u8]) -> bool {
    [&b"?="[..], b"?!", b"?<=", b"?<!"].iter().any(|p| rest.starts_with(p))
}

/// `inner` is a non-empty sequence of complete lookaround groups.
fn only_assertions(inner: &[u8]) -> bool {
    let mut i = 0;
    while i < inner.len() {
        if inner[i] != b'(' || !is_assertion(&inner[i + 1..]) {
            return false;
        }
        let mut depth = 0;
        loop {
            match inner.get(i) {
                None => return false,
                Some(b'\\') => i += 1,
                Some(b'[') => {
                    i += 1;
                    while i < inner.len() && inner[i] != b']' {
                        i += if inner[i] == b'\\' { 2 } else { 1 };
                    }
                }
                Some(b'(') => depth += 1,
                Some(b')') => {
                    depth -= 1;
                    if depth == 0 {
                        i += 1;
                        break;
                    }
                }
                _ => {}
            }
            i += 1;
        }
    }
    !inner.is_empty()
}

/// `(minimum, byte length)` of a quantifier (`*`, `+`, `?`, `{n}`, `{n,}`,
/// `{n,m}`, each optionally lazy `?` or possessive `+`) at the start of `s`.
fn quantifier(s: &[u8]) -> Option<(u64, usize)> {
    let (min, mut len) = match s.first()? {
        b'*' | b'?' => (0, 1),
        b'+' => (1, 1),
        b'{' => {
            let close = s.iter().position(|&c| c == b'}')?;
            let inner = std::str::from_utf8(&s[1..close]).ok()?;
            let lo = inner.split(',').next()?;
            if lo.is_empty()
                || !inner.bytes().all(|c| c.is_ascii_digit() || c == b',')
                || inner.matches(',').count() > 1
            {
                return None;
            }
            (lo.parse().ok()?, close + 1)
        }
        _ => return None,
    };
    if matches!(s.get(len), Some(b'?' | b'+')) {
        len += 1;
    }
    Some((min, len))
}

#[cfg(test)]
mod tests {
    use super::rewrite;

    #[test]
    fn quantified_lookarounds() {
        assert_eq!(rewrite("(?!)++|a").as_deref(), Some("(?!)|a"));
        assert_eq!(rewrite("(?!b)*a").as_deref(), Some("a"));
        assert_eq!(rewrite("x(?=[)])?+y(?<=y){2,}").as_deref(), Some("xy(?<=y)"));
        assert_eq!(rewrite("(?=a)a+[(?=]*"), None);
        assert_eq!(rewrite("(?=(a))*b"), None);
        assert_eq!(rewrite(r"\(?=a)*(?<n>x)"), None);
        assert_eq!(rewrite("(?:(?!x))?a").as_deref(), Some("a"));
        assert_eq!(rewrite("(?:(?=a)(?![b]))+a").as_deref(), Some("(?:(?=a)(?![b]))a"));
        assert_eq!(rewrite("(?:x(?!))?a"), None);
    }
}
