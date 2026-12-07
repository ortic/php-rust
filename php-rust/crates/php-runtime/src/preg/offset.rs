//! preg_match / preg_match_all `$offset`: a BYTE offset into the subject,
//! mapped onto the text view the engine searches.

use super::Engine;
use super::Caps;

/// The start byte for `$offset` (negative counts from the end, clamped at
/// 0); `None` past the end, where php fails with PREG_INTERNAL_ERROR.
pub fn start_offset(subject: &[u8], off: i64) -> Option<usize> {
    if off < 0 {
        Some((subject.len() as i64 + off).max(0) as usize)
    } else {
        (off as usize <= subject.len()).then_some(off as usize)
    }
}

/// A byte offset into the original subject as an offset into its
/// latin1-decoded view (bytes >= 0x80 become 2-byte chars), so `\G` after
/// high bytes lands where php puts it (Carbon's isoFormat "YYYY年M月" walk).
pub fn latin1_view_offset(subject: &[u8], byte_off: usize) -> usize {
    let n = byte_off.min(subject.len());
    n + subject[..n].iter().filter(|&&b| b >= 0x80).count()
}

impl Engine {
    /// [`Engine::captures_iter`] starting at byte `start` of `text`
    /// (preg_match_all's `$offset`): repeated `captures_at` so `\G` and
    /// lookbehind still see the text before `start`. A zero-width match
    /// advances one char (an empty match right after a non-empty one is
    /// kept, as in PCRE).
    pub fn captures_iter_from(&self, text: &str, start: usize) -> Vec<Caps> {
        if start == 0 {
            return self.captures_iter(text);
        }
        let mut out = Vec::new();
        let mut pos = start;
        while pos <= text.len() {
            let Some(c) = self.captures_at(text, pos) else { break };
            let (s, e) = c.get(0).map(|m| (m.start, m.end)).unwrap_or((pos, pos));
            let step = |p: usize| p + text[p..].chars().next().map_or(1, char::len_utf8);
            out.push(c);
            pos = if e > s { e } else { step(e) };
        }
        out
    }
}
