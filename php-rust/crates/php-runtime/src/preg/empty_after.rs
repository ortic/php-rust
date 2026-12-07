//! PCRE's global matching allows an empty match exactly where the previous
//! non-empty match ended (`preg_match_all('/a*/', 'baac')` is "", "aa", "",
//! ""); the `regex`, `fancy-regex` and oniguruma iterators skip it. When the
//! pattern can match empty, those matches are put back after the fact, and
//! replacements walk the corrected list.

use super::{expand_caps_template, Caps, Engine};

impl Engine {
    /// Every match in `text`, PCRE order (see the module docs).
    pub fn captures_iter(&self, text: &str) -> Vec<Caps> {
        let v = self.captures_iter_raw(text);
        if matches!(self, Engine::Anchored(_) | Engine::Remap { .. }) || !self.can_match_empty() {
            return v;
        }
        let span = |c: &Caps| c.get(0).map(|m| (m.start, m.end));
        let spans: Vec<_> = v.iter().map(span).collect();
        let mut out = Vec::with_capacity(v.len() + 1);
        for (i, c) in v.into_iter().enumerate() {
            let next = spans.get(i + 1).copied().flatten();
            out.push(c);
            let Some((s, e)) = spans[i] else { continue };
            if s == e || next.is_some_and(|(ns, _)| ns == e) {
                continue;
            }
            if let Some(c) = self.captures_at(text, e) {
                if span(&c) == Some((e, e)) {
                    out.push(c);
                }
            }
        }
        out
    }

    /// The pattern matches the empty subject with an empty match — the only
    /// patterns whose iteration can differ from PCRE's here.
    pub(super) fn can_match_empty(&self) -> bool {
        self.captures("").is_some_and(|c| c.get(0).is_some_and(|m| m.start == m.end))
    }

    /// `replace_all` / `replacen` (`limit` 0 = all) over [`Self::captures_iter`].
    pub(super) fn replace_walk(&self, text: &str, limit: usize, repl: &str) -> String {
        let mut out = String::with_capacity(text.len());
        let mut last = 0usize;
        for (n, c) in self.captures_iter(text).into_iter().enumerate() {
            if limit != 0 && n >= limit {
                break;
            }
            let Some(m) = c.get(0) else { continue };
            out.push_str(&text[last..m.start]);
            out.push_str(&expand_caps_template(&c, repl));
            last = m.end;
        }
        out.push_str(&text[last..]);
        out
    }
}
