//! ext/intl's grapheme ICU paths (php 8.5.7 grapheme_util.c /
//! grapheme_string.c): grapheme counting, collation-aware search
//! (`usearch`, honouring the 8.5 `$locale` argument), substr and levenshtein.
//! The callers (prelude intl.php) keep php's ASCII fast paths and argument
//! checks; these functions mirror the UTF-16 code paths step by step.

use super::*;

icu_extern! {
    fn ubrk_open(ty: i32, loc: *const c_char, text: *const u16, len: i32, st: *mut UErrorCode) -> *mut c_void;
    fn ubrk_setText(bi: *mut c_void, text: *const u16, len: i32, st: *mut UErrorCode);
    fn ubrk_close(bi: *mut c_void);
    fn ubrk_first(bi: *mut c_void) -> i32;
    fn ubrk_last(bi: *mut c_void) -> i32;
    fn ubrk_next(bi: *mut c_void) -> i32;
    fn ubrk_previous(bi: *mut c_void) -> i32;
    fn ubrk_current(bi: *const c_void) -> i32;
    fn ubrk_isBoundary(bi: *mut c_void, off: i32) -> bool;
    fn usearch_open(pat: *const u16, plen: i32, text: *const u16, tlen: i32, loc: *const c_char, bi: *mut c_void, st: *mut UErrorCode) -> *mut c_void;
    fn usearch_getCollator(s: *const c_void) -> *mut c_void;
    fn usearch_reset(s: *mut c_void);
    fn usearch_setOffset(s: *mut c_void, pos: i32, st: *mut UErrorCode);
    fn usearch_next(s: *mut c_void, st: *mut UErrorCode) -> i32;
    fn usearch_last(s: *mut c_void, st: *mut UErrorCode) -> i32;
    fn usearch_close(s: *mut c_void);
    fn ucol_open(loc: *const c_char, st: *mut UErrorCode) -> *mut c_void;
    fn ucol_close(c: *mut c_void);
    fn ucol_setAttribute(c: *mut c_void, attr: i32, v: i32, st: *mut UErrorCode);
    fn ucol_strcoll(c: *const c_void, a: *const u16, al: i32, b: *const u16, bl: i32) -> i32;
}

/// `UBRK_DONE` / `USEARCH_DONE`.
const DONE: i32 = -1;

/// A grapheme-search failure: an ICU status with php's custom message, or
/// the offset ValueError ("must be contained in argument #1").
#[derive(Debug)]
pub enum GrErr {
    Status(UErrorCode, &'static str),
    Offset,
}

/// A character break iterator over `text` (which must outlive it).
struct Brk(*mut c_void);
impl Drop for Brk {
    fn drop(&mut self) {
        // SAFETY: opened by `brk`, closed once.
        unsafe { sys::ubrk_close(self.0) }
    }
}
impl Brk {
    fn next(&self) -> i32 {
        // SAFETY: live iterator (all the methods below too).
        unsafe { sys::ubrk_next(self.0) }
    }
    fn previous(&self) -> i32 {
        unsafe { sys::ubrk_previous(self.0) }
    }
    fn last(&self) -> i32 {
        unsafe { sys::ubrk_last(self.0) }
    }
    fn first(&self) -> i32 {
        unsafe { sys::ubrk_first(self.0) }
    }
    fn current(&self) -> i32 {
        unsafe { sys::ubrk_current(self.0) }
    }
}

/// grapheme_get_break_iterator + ubrk_setText; Err(.., true) when the
/// iterator could not be opened, Err(.., false) when setText failed.
fn brk(text: &[u16]) -> Result<Brk, (UErrorCode, bool)> {
    let mut st = U_ZERO_ERROR;
    // UBRK_CHARACTER (0); the locale has no effect on it.
    // SAFETY: no text yet; the handle is owned by `Brk`.
    let b = unsafe { sys::ubrk_open(0, std::ptr::null(), std::ptr::null(), 0, &mut st) };
    if st > 0 || b.is_null() {
        return Err((st, true));
    }
    let b = Brk(b);
    // SAFETY: `text` outlives the iterator at every call site.
    unsafe { sys::ubrk_setText(b.0, text.as_ptr(), text.len() as i32, &mut st) };
    if st > 0 {
        return Err((st, false));
    }
    Ok(b)
}

/// grapheme_split_string: the number of grapheme clusters (`None` when no
/// iterator could be set up).
fn split_count(text: &[u16]) -> Option<i64> {
    let b = brk(text).ok()?;
    let mut n = 0;
    while b.next() != DONE {
        n += 1;
    }
    Some(n)
}

/// grapheme_strlen's UTF-16 path: `Ok(None)` maps to php's `false`.
pub fn gr_count(s: &[u8]) -> Result<Option<i64>, UErrorCode> {
    Ok(split_count(&to_u16(s)?))
}

/// grapheme_get_haystack_offset: the UTF-16 position `offset` graphemes
/// from the start (or, negative, from the end); -1 when out of range.
fn haystack_offset(b: &Brk, mut offset: i32) -> i32 {
    if offset == 0 {
        return 0;
    }
    let back = offset < 0;
    if back {
        b.last();
    }
    let mut pos = 0;
    while pos != DONE && offset != 0 {
        pos = if back { b.previous() } else { b.next() };
        if pos != DONE {
            offset += if back { 1 } else { -1 };
        }
    }
    if offset != 0 { -1 } else { pos }
}

struct Search(*mut c_void);
impl Drop for Search {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: opened by usearch_open, closed once.
            unsafe { sys::usearch_close(self.0) }
        }
    }
}

/// grapheme_strpos_utf16 → (grapheme position or -1, UTF-16 match offset
/// or -1). php quirk kept: an empty needle answers a UTF-16 offset.
pub fn gr_strpos(hay: &[u8], needle: &[u8], offset: i32, ci: bool, last: bool, locale: &[u8]) -> Result<(i32, i32), GrErr> {
    let uh = to_u16(hay).map_err(|s| GrErr::Status(s, "Error converting input string to UTF-16"))?;
    let un = to_u16(needle).map_err(|s| GrErr::Status(s, "Error converting needle string to UTF-16"))?;
    let bi = brk(&uh).map_err(|(s, open)| GrErr::Status(s, if open { "Failed to get iterator" } else { "Failed to set up iterator" }))?;
    let mut offset_pos = 0;
    if un.is_empty() {
        offset_pos = haystack_offset(&bi, offset);
        if offset_pos == -1 {
            return Err(GrErr::Offset);
        }
        return Ok((if last && offset >= 0 { uh.len() as i32 } else { offset_pos }, -1));
    }
    let loc = cstr(locale);
    let mut st = U_ZERO_ERROR;
    // SAFETY: needle, haystack and iterator outlive the search (dropped first).
    let src = Search(unsafe { sys::usearch_open(un.as_ptr(), un.len() as i32, uh.as_ptr(), uh.len() as i32, loc.as_ptr(), bi.0, &mut st) });
    if st > 0 {
        return Err(GrErr::Status(st, "Error creating search object"));
    }
    if ci {
        // SAFETY: the search owns its collator. UCOL_STRENGTH (5) = UCOL_SECONDARY (1).
        unsafe {
            let coll = sys::usearch_getCollator(src.0);
            sys::ucol_setAttribute(coll, 5, 1, &mut st);
        }
        if st > 0 {
            return Err(GrErr::Status(st, "Error setting collation strength"));
        }
        // SAFETY: live search.
        unsafe { sys::usearch_reset(src.0) };
    }
    if offset != 0 {
        offset_pos = haystack_offset(&bi, offset);
        if offset_pos == -1 {
            return Err(GrErr::Offset);
        }
        // SAFETY: live search.
        unsafe { sys::usearch_setOffset(src.0, if last { 0 } else { offset_pos }, &mut st) };
        if st > 0 {
            return Err(GrErr::Status(st, "Invalid search offset"));
        }
    }
    // SAFETY (block): live search.
    let mut char_pos = if last {
        if offset >= 0 {
            let p = unsafe { sys::usearch_last(src.0, &mut st) };
            if p < offset_pos { DONE } else { p }
        } else {
            let mut prev = DONE;
            loop {
                let p = unsafe { sys::usearch_next(src.0, &mut st) };
                if p == DONE || p > offset_pos {
                    break prev;
                }
                prev = p;
            }
        }
    } else {
        unsafe { sys::usearch_next(src.0, &mut st) }
    };
    if st > 0 {
        return Err(GrErr::Status(st, "Error looking up string"));
    }
    // SAFETY: live iterator.
    if char_pos != DONE && unsafe { sys::ubrk_isBoundary(bi.0, char_pos) } {
        // grapheme_count_graphemes re-targets the iterator at the prefix.
        let n = split_count(&uh[..char_pos as usize]).unwrap_or(0) as i32;
        return Ok((n, char_pos));
    }
    char_pos = DONE;
    Ok((char_pos, -1))
}

/// grapheme_substr's UTF-16 path (`start`/`length` already range-checked,
/// `length` = byte length when omitted). `Ok(None)` maps to php's `false`.
pub fn gr_substr(s: &[u8], mut start: i32, mut length: i64) -> Result<Option<Vec<u8>>, GrErr> {
    let str_len = s.len() as i64;
    let u = to_u16(s).map_err(|st| GrErr::Status(st, "Error converting input string to UTF-16"))?;
    let Ok(bi) = brk(&u) else { return Ok(None) };
    let fwd = start >= 0;
    if !fwd {
        bi.last();
    }
    let mut start_pos = 0;
    while start != 0 {
        start_pos = if fwd { bi.next() } else { bi.previous() };
        if start_pos == DONE {
            break;
        }
        start += if fwd { -1 } else { 1 };
    }
    if start != 0 {
        if start > 0 {
            return Ok(Some(Vec::new()));
        }
        // Argument #2 too negative: from the start.
        start_pos = 0;
        bi.first();
    }
    let sp = start_pos as usize;
    if length >= str_len {
        return Ok(Some(from_u16(&u[sp..])));
    }
    if length == 0 {
        return Ok(Some(Vec::new()));
    }
    let fwd = length >= 0;
    if !fwd {
        bi.last();
    }
    let mut end_pos = 0;
    while length != 0 {
        end_pos = if fwd { bi.next() } else { bi.previous() };
        if end_pos == DONE {
            break;
        }
        length += if fwd { -1 } else { 1 };
    }
    if end_pos == DONE {
        if length < 0 {
            return Ok(Some(Vec::new()));
        }
        end_pos = u.len() as i32;
    }
    if start_pos > end_pos {
        return Ok(Some(Vec::new()));
    }
    Ok(Some(from_u16(&u[sp..end_pos as usize])))
}

struct Coll(*mut c_void);
impl Drop for Coll {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: opened by ucol_open, closed once.
            unsafe { sys::ucol_close(self.0) }
        }
    }
}

/// grapheme_levenshtein's body after the cost checks (graphemes compared
/// with a `locale` collator). `Ok(None)` maps to php's `false`.
pub fn gr_levenshtein(a: &[u8], b: &[u8], ins: i64, rep: i64, del: i64, locale: &[u8]) -> Result<Option<i64>, GrErr> {
    let (a, b) = if a.len() < b.len() && ins == rep && rep == del { (b, a) } else { (a, b) };
    let u1 = to_u16(a).map_err(|s| GrErr::Status(s, "Error converting input string to UTF-16"))?;
    let u2 = to_u16(b).map_err(|s| GrErr::Status(s, "Error converting input string to UTF-16"))?;
    let (Some(n1), Some(n2)) = (split_count(&u1), split_count(&u2)) else { return Ok(None) };
    if n1 == 0 {
        return Ok(Some(n2 * ins));
    }
    if n2 == 0 {
        return Ok(Some(n1 * del));
    }
    let b1 = brk(&u1).map_err(|(s, open)| {
        GrErr::Status(s, if open { "Error on grapheme_get_break_iterator for argument #1 ($string1)" } else { "Error on ubrk_setText for argument #1 ($string1)" })
    })?;
    let b2 = brk(&u2).map_err(|(s, open)| {
        GrErr::Status(s, if open { "Error on grapheme_get_break_iterator for argument #2 ($string2)" } else { "Error on ubrk_setText for argument #2 ($string2)" })
    })?;
    let loc = cstr(locale);
    let mut st = U_ZERO_ERROR;
    // SAFETY: valid C string; owned by `Coll`.
    let coll = Coll(unsafe { sys::ucol_open(loc.as_ptr(), &mut st) });
    if st > 0 {
        return Err(GrErr::Status(st, "Error on ucol_open"));
    }
    let n2 = n2 as usize;
    let mut p1: Vec<i64> = (0..=n2).map(|i| i as i64 * ins).collect();
    let mut p2 = vec![0i64; n2 + 1];
    loop {
        let c1 = b1.current();
        let pos1 = b1.next();
        if pos1 == DONE {
            break;
        }
        p2[0] = p1[0] + del;
        let mut i2 = 0;
        loop {
            let c2 = b2.current();
            let pos2 = b2.next();
            if pos2 == DONE {
                break;
            }
            // SAFETY: both ranges lie inside their UTF-16 buffers.
            let eq = unsafe {
                sys::ucol_strcoll(coll.0, u1.as_ptr().add(c1 as usize), pos1 - c1, u2.as_ptr().add(c2 as usize), pos2 - c2)
            } == 0;
            let c0 = if eq { p1[i2] } else { p1[i2] + rep };
            p2[i2 + 1] = c0.min(p1[i2 + 1] + del).min(p2[i2] + ins);
            i2 += 1;
        }
        b2.first();
        std::mem::swap(&mut p1, &mut p2);
    }
    Ok(Some(p1[n2]))
}
