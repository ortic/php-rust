//! Full (SpecialCasing) titlecase of one code point, for mbstring's
//! MB_CASE_TITLE: Rust's std has upper/lower mappings only.

use super::*;

icu_extern! {
    fn ucasemap_open(loc: *const c_char, options: u32, st: *mut UErrorCode) -> *mut c_void;
    fn ucasemap_close(csm: *mut c_void);
    fn ucasemap_utf8ToTitle(csm: *mut c_void, dest: *mut c_char, cap: i32, src: *const c_char, len: i32, st: *mut UErrorCode) -> i32;
    fn u_totitle(c: i32) -> i32;
    fn u_tolower(c: i32) -> i32;
    fn u_hasBinaryProperty(c: i32, which: i32) -> i8;
}

/// UCHAR_CASED / UCHAR_CASE_IGNORABLE (mbstring's php_unicode_is_cased /
/// php_unicode_is_case_ignorable).
pub fn cased(c: char) -> bool {
    // SAFETY: a plain property lookup on a valid code point.
    unsafe { sys::u_hasBinaryProperty(c as i32, 49) != 0 }
}
pub fn case_ignorable(c: char) -> bool {
    // SAFETY: as above.
    unsafe { sys::u_hasBinaryProperty(c as i32, 50) != 0 }
}
/// The simple (1:1) lowercase mapping.
pub fn simple_lower(c: char) -> char {
    // SAFETY: as above.
    char::from_u32(unsafe { sys::u_tolower(c as i32) } as u32).unwrap_or(c)
}

/// `U_TITLECASE_WHOLE_STRING`: the source is one word, no break iterator.
const WHOLE_STRING: u32 = 0x20;

/// The titlecase mapping of `c`: full (ß → "Ss", ﬁ → "Fi") or, with
/// `full == false`, the simple 1:1 one (MB_CASE_TITLE_SIMPLE); Ǆ → "ǅ" in both.
pub fn title_case(c: char, full: bool) -> String {
    let mut up = c.to_uppercase();
    if up.len() == 1 || !full {
        // No SpecialCasing entry: the simple mapping is the full one.
        // SAFETY: a plain property lookup on a valid code point.
        let t = unsafe { sys::u_totitle(c as i32) };
        return char::from_u32(t as u32).unwrap_or(c).to_string();
    }
    let mut src = [0u8; 4];
    let src = c.encode_utf8(&mut src);
    let mut out = [0u8; 32];
    let mut st = U_ZERO_ERROR;
    // SAFETY: the map is opened and closed here; `out` bounds the write and
    // a too-small buffer only sets an error status.
    let n = unsafe {
        let csm = sys::ucasemap_open(c"".as_ptr(), WHOLE_STRING, &mut st);
        if csm.is_null() || st > 0 {
            return up.by_ref().collect();
        }
        let n = sys::ucasemap_utf8ToTitle(csm, out.as_mut_ptr().cast(), out.len() as i32, src.as_ptr().cast(), src.len() as i32, &mut st);
        sys::ucasemap_close(csm);
        n
    };
    match std::str::from_utf8(out.get(..n.max(0) as usize).unwrap_or(&[])) {
        Ok(s) if st <= 0 && n > 0 => s.to_string(),
        _ => up.collect(),
    }
}
