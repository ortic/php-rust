//! PCRE2's NO_AUTO_CAPTURE: the `/n` modifier (php 8.2) and the inline
//! `(?n)` / `(?n:…)` / `(?-n)` flag (nette's Validators::isUrl). Neither Rust
//! engine knows it, so in its scope a plain `(` is rewritten to `(?:`; named
//! groups keep capturing.

/// The rewritten pattern, or `None` when no-auto-capture is not in play.
pub(crate) fn rewrite(p: &str, global: bool, ext: bool) -> Option<String> {
    if !global && !p.contains("n)") && !p.contains("n:") {
        return None;
    }
    let b = p.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(p.len() + 8);
    let mut scopes = vec![global]; // the n state per open group
    let (mut i, mut changed, mut in_class) = (0, global, false);
    while i < b.len() {
        let c = b[i];
        if c == b'\\' {
            let end = (i + 2).min(b.len());
            out.extend_from_slice(&b[i..end]);
            i = end;
            continue;
        }
        if in_class {
            in_class = c != b']';
        } else if c == b'[' {
            in_class = true;
            if b.get(i + 1) == Some(&b']') || (b.get(i + 1) == Some(&b'^') && b.get(i + 2) == Some(&b']')) {
                let skip = if b[i + 1] == b'^' { 3 } else { 2 };
                out.extend_from_slice(&b[i..i + skip]);
                i += skip;
                continue;
            }
        } else if c == b'#' && ext {
            let end = p[i..].find('\n').map_or(b.len(), |e| i + e);
            out.extend_from_slice(&b[i..end]);
            i = end;
            continue;
        } else if c == b'(' {
            let n = *scopes.last().unwrap_or(&false);
            if b.get(i + 1) == Some(&b'?') {
                // A flag group `(?flags)` / `(?flags:`: strip `n`, track it.
                let rest = &p[i + 2..];
                let flen = rest.bytes().take_while(|c| c.is_ascii_alphabetic() || *c == b'-').count();
                let term = rest.as_bytes().get(flen).copied();
                let flags = &rest[..flen];
                if flen > 0 && matches!(term, Some(b')') | Some(b':')) && flags.contains('n') {
                    let (on, off) = flags.split_once('-').unwrap_or((flags, ""));
                    let state = if off.contains('n') { false } else if on.contains('n') { true } else { n };
                    let kept: String = flags.chars().filter(|&f| f != 'n').collect();
                    changed = true;
                    let kept = if kept.ends_with('-') { kept.trim_end_matches('-').to_string() } else { kept };
                    if term == Some(b')') {
                        *scopes.last_mut().expect("root scope") = state;
                        if !kept.is_empty() { out.extend_from_slice(format!("(?{kept})").as_bytes()); }
                    } else {
                        scopes.push(state);
                        out.extend_from_slice(format!("(?{kept}:").as_bytes());
                    }
                    i += 2 + flen + 1;
                    continue;
                }
                scopes.push(n);
            } else if b.get(i + 1) == Some(&b'*') {
                scopes.push(n); // a verb `(*…)`: never a capture
            } else {
                scopes.push(n);
                if n {
                    out.extend_from_slice(b"(?:");
                    i += 1;
                    continue;
                }
            }
        } else if c == b')' && scopes.len() > 1 {
            scopes.pop();
        }
        out.push(c);
        i += 1;
    }
    // Only ASCII was inserted or removed between whole UTF-8 sequences.
    changed.then(|| String::from_utf8(out).ok()).flatten()
}
