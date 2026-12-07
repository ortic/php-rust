//! mb_convert_case MB_CASE_TITLE / MB_CASE_TITLE_SIMPLE, ported from php 8.5.7
//! php_unicode.c: outside a word a char is title-cased, inside it lower-cased;
//! a case-ignorable char (combining mark, apostrophe, …) keeps the state,
//! anything else starts a word iff it is cased. Full mode applies
//! SpecialCasing and the final-sigma rule.

use php_types::icuio::{case_ignorable, cased, simple_lower, title_case};

/// Title-case `bytes`; an invalid sequence becomes the substitute character
/// and leaves the word state alone (php's error marker skips it).
pub(crate) fn title(bytes: &[u8], full: bool) -> Vec<u8> {
    let mut out = Vec::with_capacity(bytes.len());
    let mut title_mode = false;
    for chunk in bytes.utf8_chunks() {
        let chars: Vec<char> = chunk.valid().chars().collect();
        for (i, &c) in chars.iter().enumerate() {
            let mapped = if !title_mode {
                title_case(c, full)
            } else if full && c == 'Σ' && !next_cased(&chars[i + 1..]) {
                "ς".to_string()
            } else if full {
                c.to_lowercase().collect()
            } else {
                simple_lower(c).to_string()
            };
            out.extend_from_slice(mapped.as_bytes());
            if !case_ignorable(c) {
                title_mode = cased(c);
            }
        }
        if !chunk.invalid().is_empty() {
            let mut sub = String::new();
            crate::mbstring::push_subst_decode(&mut sub);
            out.extend_from_slice(sub.as_bytes());
        }
    }
    out
}

/// Final sigma: the next non-case-ignorable char is cased.
fn next_cased(rest: &[char]) -> bool {
    rest.iter().find(|&&c| !case_ignorable(c)).is_some_and(|&c| cased(c))
}
