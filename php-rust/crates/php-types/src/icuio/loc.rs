//! Locale keywords (`uloc_openKeywords`), as ext/intl's locale_get_keywords reads them.

use super::*;

icu_extern! {
    fn uloc_openKeywords(loc: *const c_char, st: *mut UErrorCode) -> *mut c_void;
    fn uloc_getKeywordValue(loc: *const c_char, kw: *const c_char, out: *mut c_char, cap: i32, st: *mut UErrorCode) -> i32;
}

/// The `(keyword, value)` pairs of `loc` in ICU's enumeration order;
/// `Ok(None)` when ICU opens no keyword enumeration (php then returns null).
pub fn locale_keywords(loc: &[u8]) -> Result<Option<Vec<(Vec<u8>, Vec<u8>)>>, UErrorCode> {
    let l = cstr(loc);
    let mut st = U_ZERO_ERROR;
    // SAFETY: valid C string; the enumeration is closed below.
    let e = unsafe { sys::uloc_openKeywords(l.as_ptr(), &mut st) };
    if e.is_null() {
        return Ok(None);
    }
    let mut out = Vec::new();
    let mut res = Ok(());
    loop {
        let mut n = 0;
        // SAFETY: live enumeration; the key stays valid until the next call.
        let k = unsafe { super::sys::uenum_next(e, &mut n, &mut st) };
        if k.is_null() || st > 0 {
            break;
        }
        // SAFETY: ICU returns `n` bytes at `k`.
        let key = unsafe { std::slice::from_raw_parts(k as *const u8, n as usize) }.to_vec();
        let kc = cstr(&key);
        // SAFETY: valid C strings in, sized buffer out.
        match fill_c(|o, cap, s| unsafe { sys::uloc_getKeywordValue(l.as_ptr(), kc.as_ptr(), o, cap, s) }) {
            Ok(v) => out.push((key, v)),
            Err(s) => {
                res = Err(s);
                break;
            }
        }
    }
    // SAFETY: opened above, closed once.
    unsafe { super::sys::uenum_close(e) };
    res.map(|()| Some(out))
}
