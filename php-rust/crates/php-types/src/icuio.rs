//! ext/intl's native side: a thin FFI over the **system ICU** (libicuuc +
//! libicui18n), the very library the PHP oracle's intl links (ICU 78.2 on
//! both), so formatted numbers, collation order and display names are
//! byte-identical. ICU exports version-suffixed C symbols (`unum_open_78`);
//! build.rs probes the installed major and hands the suffix in as
//! `PHPR_ICU_SUFFIX` (empty for a `U_DISABLE_RENAMING` build).
//!
//! Strings cross the boundary as UTF-16 (`Vec<u16>`); [`to_u16`] is strict like
//! `intl_convert_utf8_to_utf16` (invalid UTF-8 → `U_INVALID_CHAR_FOUND`).
//! Every fallible call returns `Err(status)` with ICU's `UErrorCode` (> 0);
//! warnings (< 0) are not failures, as in `U_FAILURE`.

use std::ffi::{c_char, c_void, CStr, CString};

pub type UErrorCode = i32;
pub const U_ZERO_ERROR: UErrorCode = 0;
pub const U_ILLEGAL_ARGUMENT_ERROR: UErrorCode = 1;
pub const U_INVALID_CHAR_FOUND: UErrorCode = 10;
pub const U_BUFFER_OVERFLOW_ERROR: UErrorCode = 15;
pub const U_UNSUPPORTED_ERROR: UErrorCode = 16;

#[repr(C)]
pub struct UParseError {
    pub line: i32,
    pub offset: i32,
    pub pre_context: [u16; 16],
    pub post_context: [u16; 16],
}

impl UParseError {
    fn new() -> Self {
        UParseError { line: 0, offset: 0, pre_context: [0; 16], post_context: [0; 16] }
    }
}

macro_rules! icu_extern {
    ($( fn $name:ident ( $($a:ident : $t:ty),* $(,)? ) $(-> $r:ty)? ; )*) => {
        #[allow(non_snake_case)]
        mod sys {
            use super::*;
            unsafe extern "C" {
                $(
                    #[link_name = concat!(stringify!($name), env!("PHPR_ICU_SUFFIX"))]
                    pub fn $name($($a: $t),*) $(-> $r)?;
                )*
            }
        }
    };
}

icu_extern! {
    fn u_errorName(code: UErrorCode) -> *const c_char;
    fn uloc_getDefault() -> *const c_char;
    fn uloc_getISO3Language(loc: *const c_char) -> *const c_char;
    fn uloc_canonicalize(loc: *const c_char, out: *mut c_char, cap: i32, st: *mut UErrorCode) -> i32;
    fn uloc_getLanguage(loc: *const c_char, out: *mut c_char, cap: i32, st: *mut UErrorCode) -> i32;
    fn uloc_getScript(loc: *const c_char, out: *mut c_char, cap: i32, st: *mut UErrorCode) -> i32;
    fn uloc_getCountry(loc: *const c_char, out: *mut c_char, cap: i32, st: *mut UErrorCode) -> i32;
    fn uloc_getVariant(loc: *const c_char, out: *mut c_char, cap: i32, st: *mut UErrorCode) -> i32;
    fn uloc_getDisplayName(loc: *const c_char, disp: *const c_char, out: *mut u16, cap: i32, st: *mut UErrorCode) -> i32;
    fn uloc_getDisplayLanguage(loc: *const c_char, disp: *const c_char, out: *mut u16, cap: i32, st: *mut UErrorCode) -> i32;
    fn uloc_getDisplayScript(loc: *const c_char, disp: *const c_char, out: *mut u16, cap: i32, st: *mut UErrorCode) -> i32;
    fn uloc_getDisplayCountry(loc: *const c_char, disp: *const c_char, out: *mut u16, cap: i32, st: *mut UErrorCode) -> i32;
    fn uloc_getDisplayVariant(loc: *const c_char, disp: *const c_char, out: *mut u16, cap: i32, st: *mut UErrorCode) -> i32;
    fn unum_open(style: i32, pat: *const u16, plen: i32, loc: *const c_char, pe: *mut UParseError, st: *mut UErrorCode) -> *mut c_void;
    fn unum_close(f: *mut c_void);
    fn unum_clone(f: *const c_void, st: *mut UErrorCode) -> *mut c_void;
    fn unum_format(f: *const c_void, n: i32, out: *mut u16, cap: i32, pos: *mut c_void, st: *mut UErrorCode) -> i32;
    fn unum_formatInt64(f: *const c_void, n: i64, out: *mut u16, cap: i32, pos: *mut c_void, st: *mut UErrorCode) -> i32;
    fn unum_formatDouble(f: *const c_void, n: f64, out: *mut u16, cap: i32, pos: *mut c_void, st: *mut UErrorCode) -> i32;
    fn unum_formatDoubleCurrency(f: *const c_void, n: f64, cur: *mut u16, out: *mut u16, cap: i32, pos: *mut c_void, st: *mut UErrorCode) -> i32;
    fn unum_parse(f: *const c_void, t: *const u16, len: i32, pp: *mut i32, st: *mut UErrorCode) -> i32;
    fn unum_parseInt64(f: *const c_void, t: *const u16, len: i32, pp: *mut i32, st: *mut UErrorCode) -> i64;
    fn unum_parseDouble(f: *const c_void, t: *const u16, len: i32, pp: *mut i32, st: *mut UErrorCode) -> f64;
    fn unum_parseDoubleCurrency(f: *const c_void, t: *const u16, len: i32, pp: *mut i32, cur: *mut u16, st: *mut UErrorCode) -> f64;
    fn unum_getAttribute(f: *const c_void, attr: i32) -> i32;
    fn unum_setAttribute(f: *mut c_void, attr: i32, v: i32);
    fn unum_getDoubleAttribute(f: *const c_void, attr: i32) -> f64;
    fn unum_setDoubleAttribute(f: *mut c_void, attr: i32, v: f64);
    fn unum_getTextAttribute(f: *const c_void, tag: i32, out: *mut u16, cap: i32, st: *mut UErrorCode) -> i32;
    fn unum_setTextAttribute(f: *mut c_void, tag: i32, v: *const u16, len: i32, st: *mut UErrorCode);
    fn unum_getSymbol(f: *const c_void, sym: i32, out: *mut u16, cap: i32, st: *mut UErrorCode) -> i32;
    fn unum_setSymbol(f: *mut c_void, sym: i32, v: *const u16, len: i32, st: *mut UErrorCode);
    fn unum_toPattern(f: *const c_void, localized: bool, out: *mut u16, cap: i32, st: *mut UErrorCode) -> i32;
    fn unum_applyPattern(f: *mut c_void, localized: bool, pat: *const u16, len: i32, pe: *mut UParseError, st: *mut UErrorCode);
    fn unum_getLocaleByType(f: *const c_void, ty: i32, st: *mut UErrorCode) -> *const c_char;
    fn uloc_isRightToLeft(loc: *const c_char) -> bool;
    fn uloc_acceptLanguageFromHTTP(out: *mut c_char, cap: i32, res: *mut i32, http: *const c_char, avail: *mut c_void, st: *mut UErrorCode) -> i32;
    fn ures_openAvailableLocales(pkg: *const c_char, st: *mut UErrorCode) -> *mut c_void;
    fn uenum_close(e: *mut c_void);
    fn uenum_unext(e: *mut c_void, len: *mut i32, st: *mut UErrorCode) -> *const u16;
    fn utrans_openU(id: *const u16, idlen: i32, dir: i32, rules: *const u16, rlen: i32, pe: *mut UParseError, st: *mut UErrorCode) -> *mut c_void;
    fn utrans_openInverse(t: *const c_void, st: *mut UErrorCode) -> *mut c_void;
    fn utrans_clone(t: *const c_void, st: *mut UErrorCode) -> *mut c_void;
    fn utrans_close(t: *mut c_void);
    fn utrans_getUnicodeID(t: *const c_void, len: *mut i32) -> *const u16;
    fn utrans_openIDs(st: *mut UErrorCode) -> *mut c_void;
    fn utrans_transUChars(t: *const c_void, text: *mut u16, len: *mut i32, cap: i32, start: i32, limit: *mut i32, st: *mut UErrorCode);
    fn udat_open(ts: i32, ds: i32, loc: *const c_char, tz: *const u16, tzl: i32, pat: *const u16, pl: i32, st: *mut UErrorCode) -> *mut c_void;
    fn udat_close(f: *mut c_void);
    fn udat_clone(f: *const c_void, st: *mut UErrorCode) -> *mut c_void;
    fn udat_format(f: *const c_void, d: f64, out: *mut u16, cap: i32, pos: *mut c_void, st: *mut UErrorCode) -> i32;
    fn udat_parse(f: *const c_void, t: *const u16, len: i32, pp: *mut i32, st: *mut UErrorCode) -> f64;
    fn udat_toPattern(f: *const c_void, localized: bool, out: *mut u16, cap: i32, st: *mut UErrorCode) -> i32;
    fn udat_applyPattern(f: *mut c_void, localized: bool, pat: *const u16, len: i32);
    fn udat_isLenient(f: *const c_void) -> bool;
    fn udat_setLenient(f: *mut c_void, v: bool);
    fn udat_getLocaleByType(f: *const c_void, ty: i32, st: *mut UErrorCode) -> *const c_char;
    fn udat_getCalendar(f: *const c_void) -> *const c_void;
    fn udat_setCalendar(f: *mut c_void, cal: *const c_void);
    fn ucal_open(tz: *const u16, tzl: i32, loc: *const c_char, ty: i32, st: *mut UErrorCode) -> *mut c_void;
    fn ucal_clone(c: *const c_void, st: *mut UErrorCode) -> *mut c_void;
    fn ucal_close(c: *mut c_void);
    fn ucal_setTimeZone(c: *mut c_void, tz: *const u16, tzl: i32, st: *mut UErrorCode);
    fn ucal_getTimeZoneID(c: *const c_void, out: *mut u16, cap: i32, st: *mut UErrorCode) -> i32;
    fn ucal_clear(c: *mut c_void);
    fn ucal_setDateTime(c: *mut c_void, y: i32, m: i32, d: i32, h: i32, mi: i32, s: i32, st: *mut UErrorCode);
    fn ucal_getMillis(c: *const c_void, st: *mut UErrorCode) -> f64;
    fn ucal_getCanonicalTimeZoneID(id: *const u16, len: i32, out: *mut u16, cap: i32, sys: *mut bool, st: *mut UErrorCode) -> i32;
    fn ucol_open(loc: *const c_char, st: *mut UErrorCode) -> *mut c_void;
    fn ucol_close(c: *mut c_void);
    fn ucol_strcoll(c: *const c_void, s: *const u16, sl: i32, t: *const u16, tl: i32) -> i32;
    fn ucol_setAttribute(c: *mut c_void, attr: i32, v: i32, st: *mut UErrorCode);
    fn ucol_getAttribute(c: *const c_void, attr: i32, st: *mut UErrorCode) -> i32;
    fn ucol_setStrength(c: *mut c_void, v: i32);
    fn ucol_getStrength(c: *const c_void) -> i32;
    fn ucol_getSortKey(c: *const c_void, s: *const u16, len: i32, out: *mut u8, cap: i32) -> i32;
    fn ucol_getLocaleByType(c: *const c_void, ty: i32, st: *mut UErrorCode) -> *const c_char;
}

/// The ICU version phpr was built against (`INTL_ICU_VERSION`).
pub fn icu_version() -> String {
    env!("PHPR_ICU_VERSION").to_string()
}

/// `u_errorName`: `"U_ZERO_ERROR"`, `"U_PARSE_ERROR"`, … (`"[BOGUS UErrorCode]"`
/// out of range, as ICU says).
pub fn error_name(code: UErrorCode) -> String {
    // SAFETY: u_errorName returns a static NUL-terminated string for any code.
    unsafe { CStr::from_ptr(sys::u_errorName(code)) }.to_string_lossy().into_owned()
}

/// Strict UTF-8 → UTF-16 (PHP's intl conversion fails on any invalid byte).
pub fn to_u16(s: &[u8]) -> Result<Vec<u16>, UErrorCode> {
    std::str::from_utf8(s).map(|s| s.encode_utf16().collect()).map_err(|_| U_INVALID_CHAR_FOUND)
}

/// UTF-16 → UTF-8 (ICU output is well-formed).
pub fn from_u16(s: &[u16]) -> Vec<u8> {
    String::from_utf16_lossy(s).into_bytes()
}

fn cstr(s: &[u8]) -> CString {
    CString::new(s.iter().copied().take_while(|&b| b != 0).collect::<Vec<u8>>()).unwrap_or_default()
}

/// Run a UTF-16 preflight-style call, growing the buffer once on overflow.
fn fill_u16(mut f: impl FnMut(*mut u16, i32, &mut UErrorCode) -> i32) -> Result<Vec<u16>, UErrorCode> {
    let mut buf = vec![0u16; 128];
    let mut st = U_ZERO_ERROR;
    let mut n = f(buf.as_mut_ptr(), buf.len() as i32, &mut st);
    if st == U_BUFFER_OVERFLOW_ERROR || n as usize > buf.len() {
        buf = vec![0u16; n.max(0) as usize + 1];
        st = U_ZERO_ERROR;
        n = f(buf.as_mut_ptr(), buf.len() as i32, &mut st);
    }
    if st > 0 {
        return Err(st);
    }
    buf.truncate(n.max(0) as usize);
    Ok(buf)
}

fn fill_c(mut f: impl FnMut(*mut c_char, i32, &mut UErrorCode) -> i32) -> Result<Vec<u8>, UErrorCode> {
    let mut buf = vec![0u8; 160];
    let mut st = U_ZERO_ERROR;
    let mut n = f(buf.as_mut_ptr() as *mut c_char, buf.len() as i32, &mut st);
    if st == U_BUFFER_OVERFLOW_ERROR || n as usize > buf.len() {
        buf = vec![0u8; n.max(0) as usize + 1];
        st = U_ZERO_ERROR;
        n = f(buf.as_mut_ptr() as *mut c_char, buf.len() as i32, &mut st);
    }
    if st > 0 {
        return Err(st);
    }
    buf.truncate(n.max(0) as usize);
    Ok(buf)
}

fn static_cstr(p: *const c_char) -> Vec<u8> {
    if p.is_null() {
        return Vec::new();
    }
    // SAFETY: ICU returns NUL-terminated strings owned by the object/locale cache.
    unsafe { CStr::from_ptr(p) }.to_bytes().to_vec()
}

// ------------------------------ locales ------------------------------

/// `uloc_getDefault()` (derived from the environment's LANG/LC_* like the oracle).
pub fn locale_default() -> Vec<u8> {
    // SAFETY: returns a static NUL-terminated string.
    static_cstr(unsafe { sys::uloc_getDefault() })
}

/// `uloc_getISO3Language`: "" for a language ICU has no ISO-639 code for
/// (PHP 8.5's constructors reject such locales as invalid).
pub fn locale_iso3_language(loc: &[u8]) -> Vec<u8> {
    let l = cstr(loc);
    // SAFETY: valid C string in; ICU returns a static string.
    static_cstr(unsafe { sys::uloc_getISO3Language(l.as_ptr()) })
}

/// `uloc_isRightToLeft`.
pub fn locale_is_rtl(loc: &[u8]) -> bool {
    let l = cstr(loc);
    // SAFETY: valid C string.
    unsafe { sys::uloc_isRightToLeft(l.as_ptr()) }
}

/// `uloc_acceptLanguageFromHTTP` against ICU's available locales (what
/// Locale::acceptFromHttp does): `Ok(None)` when nothing acceptable matched.
pub fn accept_language(http: &[u8]) -> Result<Option<Vec<u8>>, UErrorCode> {
    let h = cstr(http);
    let mut st = U_ZERO_ERROR;
    // SAFETY: NULL package = ICU's root data; closed below.
    let avail = unsafe { sys::ures_openAvailableLocales(std::ptr::null(), &mut st) };
    if st > 0 {
        return Err(st);
    }
    let mut out = vec![0u8; 157];
    let mut res = 0i32;
    // SAFETY: sized buffer (INTL_MAX_LOCALE_LEN + 1), live enumeration.
    let n = unsafe {
        sys::uloc_acceptLanguageFromHTTP(out.as_mut_ptr() as *mut c_char, 156, &mut res, h.as_ptr(), avail, &mut st)
    };
    // SAFETY: enumeration from ures_openAvailableLocales, closed once.
    unsafe { sys::uenum_close(avail) };
    if st > 0 {
        return Err(st);
    }
    if n < 0 || res == 0 {
        return Ok(None);
    }
    out.truncate(n as usize);
    Ok(Some(out))
}

/// The `uloc_get*` field / canonicalisation family, by name.
#[derive(Clone, Copy)]
pub enum LocPart {
    Canonical,
    Language,
    Script,
    Country,
    Variant,
}

pub fn locale_part(loc: &[u8], part: LocPart) -> Result<Vec<u8>, UErrorCode> {
    let l = cstr(loc);
    // SAFETY: valid C string in, sized buffer out.
    fill_c(|out, cap, st| unsafe {
        match part {
            LocPart::Canonical => sys::uloc_canonicalize(l.as_ptr(), out, cap, st),
            LocPart::Language => sys::uloc_getLanguage(l.as_ptr(), out, cap, st),
            LocPart::Script => sys::uloc_getScript(l.as_ptr(), out, cap, st),
            LocPart::Country => sys::uloc_getCountry(l.as_ptr(), out, cap, st),
            LocPart::Variant => sys::uloc_getVariant(l.as_ptr(), out, cap, st),
        }
    })
}

/// `uloc_getDisplay{Name,Language,Script,Country,Variant}` in `disp`'s language.
pub fn locale_display(loc: &[u8], disp: &[u8], part: LocPart) -> Result<Vec<u8>, UErrorCode> {
    let (l, d) = (cstr(loc), cstr(disp));
    // SAFETY: valid C strings in, sized UTF-16 buffer out.
    fill_u16(|out, cap, st| unsafe {
        match part {
            LocPart::Canonical => sys::uloc_getDisplayName(l.as_ptr(), d.as_ptr(), out, cap, st),
            LocPart::Language => sys::uloc_getDisplayLanguage(l.as_ptr(), d.as_ptr(), out, cap, st),
            LocPart::Script => sys::uloc_getDisplayScript(l.as_ptr(), d.as_ptr(), out, cap, st),
            LocPart::Country => sys::uloc_getDisplayCountry(l.as_ptr(), d.as_ptr(), out, cap, st),
            LocPart::Variant => sys::uloc_getDisplayVariant(l.as_ptr(), d.as_ptr(), out, cap, st),
        }
    })
    .map(|u| from_u16(&u))
}

// --------------------------- number formats ---------------------------

/// An owned `UNumberFormat*` (closed on drop: no PHP-observable side effect).
pub struct NumFmt(*mut c_void);

/// What a format call formats.
pub enum NumArg {
    Int32(i32),
    Int64(i64),
    Double(f64),
}

impl NumFmt {
    /// `unum_open`; `Ok` carries the (possibly warning) status alongside.
    pub fn open(style: i32, pattern: Option<&[u16]>, locale: &[u8]) -> Result<(NumFmt, UErrorCode), UErrorCode> {
        let l = cstr(locale);
        let mut pe = UParseError::new();
        let mut st = U_ZERO_ERROR;
        let (pp, pl) = pattern.map_or((std::ptr::null(), 0), |p| (p.as_ptr(), p.len() as i32));
        // SAFETY: pattern slice outlives the call; ICU copies what it keeps.
        let f = unsafe { sys::unum_open(style, pp, pl, l.as_ptr(), &mut pe, &mut st) };
        if st > 0 || f.is_null() {
            if !f.is_null() {
                // SAFETY: f came from unum_open.
                unsafe { sys::unum_close(f) };
            }
            return Err(if st > 0 { st } else { U_ILLEGAL_ARGUMENT_ERROR });
        }
        Ok((NumFmt(f), st))
    }

    pub fn try_clone(&self) -> Result<NumFmt, UErrorCode> {
        let mut st = U_ZERO_ERROR;
        // SAFETY: self.0 is a live formatter.
        let f = unsafe { sys::unum_clone(self.0, &mut st) };
        if st > 0 || f.is_null() {
            return Err(st.max(U_ILLEGAL_ARGUMENT_ERROR));
        }
        Ok(NumFmt(f))
    }

    pub fn format(&self, n: NumArg) -> Result<Vec<u8>, UErrorCode> {
        let f = self.0;
        // SAFETY: live formatter, sized output buffer, null field position.
        fill_u16(|out, cap, st| unsafe {
            match n {
                NumArg::Int32(v) => sys::unum_format(f, v, out, cap, std::ptr::null_mut(), st),
                NumArg::Int64(v) => sys::unum_formatInt64(f, v, out, cap, std::ptr::null_mut(), st),
                NumArg::Double(v) => sys::unum_formatDouble(f, v, out, cap, std::ptr::null_mut(), st),
            }
        })
        .map(|u| from_u16(&u))
    }

    pub fn format_currency(&self, n: f64, currency: &[u16]) -> Result<Vec<u8>, UErrorCode> {
        let mut cur: Vec<u16> = currency.to_vec();
        cur.push(0);
        let f = self.0;
        // SAFETY: as format; the currency code is NUL-terminated.
        fill_u16(|out, cap, st| unsafe {
            sys::unum_formatDoubleCurrency(f, n, cur.as_mut_ptr(), out, cap, std::ptr::null_mut(), st)
        })
        .map(|u| from_u16(&u))
    }

    /// `unum_parse*` from UTF-16 position `pos` (updated in place). `kind`:
    /// 1 = int32, 2 = int64, otherwise double.
    pub fn parse(&self, text: &[u16], kind: i64, pos: &mut i32) -> Result<NumArg, UErrorCode> {
        let mut st = U_ZERO_ERROR;
        let (t, l) = (text.as_ptr(), text.len() as i32);
        // SAFETY: live formatter; text slice and pos valid for the call.
        let v = unsafe {
            match kind {
                1 => NumArg::Int32(sys::unum_parse(self.0, t, l, pos, &mut st)),
                2 => NumArg::Int64(sys::unum_parseInt64(self.0, t, l, pos, &mut st)),
                _ => NumArg::Double(sys::unum_parseDouble(self.0, t, l, pos, &mut st)),
            }
        };
        if st > 0 {
            return Err(st);
        }
        Ok(v)
    }

    /// `unum_parseDoubleCurrency` → (value, ISO currency code).
    pub fn parse_currency(&self, text: &[u16], pos: &mut i32) -> Result<(f64, Vec<u8>), UErrorCode> {
        let mut st = U_ZERO_ERROR;
        let mut cur = [0u16; 4];
        // SAFETY: live formatter; cur has room for 3 UChars + NUL.
        let v = unsafe {
            sys::unum_parseDoubleCurrency(self.0, text.as_ptr(), text.len() as i32, pos, cur.as_mut_ptr(), &mut st)
        };
        if st > 0 {
            return Err(st);
        }
        let n = cur.iter().position(|&c| c == 0).unwrap_or(3);
        Ok((v, from_u16(&cur[..n])))
    }

    pub fn attr(&self, attr: i32) -> i32 {
        // SAFETY: live formatter.
        unsafe { sys::unum_getAttribute(self.0, attr) }
    }
    pub fn set_attr(&mut self, attr: i32, v: i32) {
        // SAFETY: live formatter.
        unsafe { sys::unum_setAttribute(self.0, attr, v) }
    }
    pub fn double_attr(&self, attr: i32) -> f64 {
        // SAFETY: live formatter.
        unsafe { sys::unum_getDoubleAttribute(self.0, attr) }
    }
    pub fn set_double_attr(&mut self, attr: i32, v: f64) {
        // SAFETY: live formatter.
        unsafe { sys::unum_setDoubleAttribute(self.0, attr, v) }
    }

    pub fn text_attr(&self, tag: i32) -> Result<Vec<u8>, UErrorCode> {
        let f = self.0;
        // SAFETY: live formatter, sized buffer.
        fill_u16(|out, cap, st| unsafe { sys::unum_getTextAttribute(f, tag, out, cap, st) }).map(|u| from_u16(&u))
    }
    pub fn set_text_attr(&mut self, tag: i32, v: &[u16]) -> Result<(), UErrorCode> {
        let mut st = U_ZERO_ERROR;
        // SAFETY: live formatter; ICU copies the value.
        unsafe { sys::unum_setTextAttribute(self.0, tag, v.as_ptr(), v.len() as i32, &mut st) };
        if st > 0 { Err(st) } else { Ok(()) }
    }

    pub fn symbol(&self, sym: i32) -> Result<Vec<u8>, UErrorCode> {
        let f = self.0;
        // SAFETY: live formatter, sized buffer.
        fill_u16(|out, cap, st| unsafe { sys::unum_getSymbol(f, sym, out, cap, st) }).map(|u| from_u16(&u))
    }
    pub fn set_symbol(&mut self, sym: i32, v: &[u16]) -> Result<(), UErrorCode> {
        let mut st = U_ZERO_ERROR;
        // SAFETY: live formatter; ICU copies the value.
        unsafe { sys::unum_setSymbol(self.0, sym, v.as_ptr(), v.len() as i32, &mut st) };
        if st > 0 { Err(st) } else { Ok(()) }
    }

    pub fn pattern(&self) -> Result<Vec<u8>, UErrorCode> {
        let f = self.0;
        // SAFETY: live formatter, sized buffer.
        fill_u16(|out, cap, st| unsafe { sys::unum_toPattern(f, false, out, cap, st) }).map(|u| from_u16(&u))
    }
    pub fn set_pattern(&mut self, pat: &[u16]) -> Result<(), UErrorCode> {
        let mut st = U_ZERO_ERROR;
        let mut pe = UParseError::new();
        // SAFETY: live formatter; ICU copies the pattern.
        unsafe { sys::unum_applyPattern(self.0, false, pat.as_ptr(), pat.len() as i32, &mut pe, &mut st) };
        if st > 0 { Err(st) } else { Ok(()) }
    }

    pub fn locale(&self, ty: i32) -> Result<Vec<u8>, UErrorCode> {
        let mut st = U_ZERO_ERROR;
        // SAFETY: live formatter; result owned by it.
        let p = unsafe { sys::unum_getLocaleByType(self.0, ty, &mut st) };
        if st > 0 { Err(st) } else { Ok(static_cstr(p)) }
    }
}

impl Drop for NumFmt {
    fn drop(&mut self) {
        // SAFETY: owned pointer from unum_open/unum_clone, closed exactly once.
        unsafe { sys::unum_close(self.0) }
    }
}

// ----------------------------- date formats -----------------------------

/// Whether ICU knows time zone `id` (Olson ID or custom "GMT+hh:mm").
pub fn tz_known(id: &[u16]) -> bool {
    let mut out = [0u16; 128];
    let mut sys = false;
    let mut st = U_ZERO_ERROR;
    // SAFETY: valid slice in, sized buffer out.
    unsafe { sys::ucal_getCanonicalTimeZoneID(id.as_ptr(), id.len() as i32, out.as_mut_ptr(), 128, &mut sys, &mut st) };
    st <= 0
}

/// Milliseconds of a wall-clock date in time zone `tz` (proleptic per ICU's
/// default Gregorian calendar), for formatting a localtime() array.
pub fn wall_millis(tz: &[u16], f: [i32; 6]) -> Result<f64, UErrorCode> {
    let mut st = U_ZERO_ERROR;
    // SAFETY: calendar opened and closed here.
    unsafe {
        let c = sys::ucal_open(tz.as_ptr(), tz.len() as i32, c"".as_ptr(), 1, &mut st);
        if st > 0 || c.is_null() {
            return Err(st.max(U_ILLEGAL_ARGUMENT_ERROR));
        }
        sys::ucal_clear(c);
        sys::ucal_setDateTime(c, f[0], f[1], f[2], f[3], f[4], f[5], &mut st);
        let ms = sys::ucal_getMillis(c, &mut st);
        sys::ucal_close(c);
        if st > 0 { Err(st) } else { Ok(ms) }
    }
}

/// An owned `UDateFormat*`.
pub struct DateFmt(*mut c_void);

impl DateFmt {
    /// `udat_open`; a non-empty pattern forces `UDAT_PATTERN` styles (ext/intl).
    /// `gregorian` swaps in a Gregorian calendar like IntlDateFormatter::GREGORIAN.
    pub fn open(date: i32, time: i32, locale: &[u8], tz: &[u16], pattern: Option<&[u16]>, gregorian: bool) -> Result<DateFmt, UErrorCode> {
        let l = cstr(locale);
        let mut st = U_ZERO_ERROR;
        let (pp, pl, ds, ts) = match pattern {
            Some(p) if !p.is_empty() => (p.as_ptr(), p.len() as i32, -2, -2),
            _ => (std::ptr::null(), 0, date, time),
        };
        // SAFETY: slices outlive the call; ICU copies what it keeps.
        let f = unsafe { sys::udat_open(ts, ds, l.as_ptr(), tz.as_ptr(), tz.len() as i32, pp, pl, &mut st) };
        if st > 0 || f.is_null() {
            if !f.is_null() {
                // SAFETY: from udat_open.
                unsafe { sys::udat_close(f) };
            }
            return Err(st.max(U_ILLEGAL_ARGUMENT_ERROR));
        }
        let mut me = DateFmt(f);
        me.set_calendar(locale, tz, gregorian)?;
        Ok(me)
    }
    /// Replace the calendar: the locale's own (traditional) or Gregorian, in `tz`.
    pub fn set_calendar(&mut self, locale: &[u8], tz: &[u16], gregorian: bool) -> Result<(), UErrorCode> {
        let l = cstr(locale);
        let mut st = U_ZERO_ERROR;
        // SAFETY: calendar opened here, adopted by copy, closed here.
        unsafe {
            let c = sys::ucal_open(tz.as_ptr(), tz.len() as i32, l.as_ptr(), if gregorian { 1 } else { 0 }, &mut st);
            if st > 0 || c.is_null() {
                return Err(st.max(U_ILLEGAL_ARGUMENT_ERROR));
            }
            sys::udat_setCalendar(self.0, c);
            sys::ucal_close(c);
        }
        Ok(())
    }
    pub fn try_clone(&self) -> Result<DateFmt, UErrorCode> {
        let mut st = U_ZERO_ERROR;
        // SAFETY: live formatter.
        let f = unsafe { sys::udat_clone(self.0, &mut st) };
        if st > 0 || f.is_null() {
            return Err(st.max(U_ILLEGAL_ARGUMENT_ERROR));
        }
        Ok(DateFmt(f))
    }
    pub fn format(&self, millis: f64) -> Result<Vec<u8>, UErrorCode> {
        let f = self.0;
        // SAFETY: live formatter, sized buffer.
        fill_u16(|out, cap, st| unsafe { sys::udat_format(f, millis, out, cap, std::ptr::null_mut(), st) }).map(|u| from_u16(&u))
    }
    pub fn parse(&self, text: &[u16], pos: &mut i32) -> Result<f64, UErrorCode> {
        let mut st = U_ZERO_ERROR;
        // SAFETY: live formatter, valid slice and position.
        let v = unsafe { sys::udat_parse(self.0, text.as_ptr(), text.len() as i32, pos, &mut st) };
        if st > 0 { Err(st) } else { Ok(v) }
    }
    pub fn pattern(&self) -> Result<Vec<u8>, UErrorCode> {
        let f = self.0;
        // SAFETY: live formatter, sized buffer.
        fill_u16(|out, cap, st| unsafe { sys::udat_toPattern(f, false, out, cap, st) }).map(|u| from_u16(&u))
    }
    pub fn set_pattern(&mut self, pat: &[u16]) {
        // SAFETY: live formatter; ICU copies the pattern.
        unsafe { sys::udat_applyPattern(self.0, false, pat.as_ptr(), pat.len() as i32) }
    }
    pub fn lenient(&self) -> bool {
        // SAFETY: live formatter.
        unsafe { sys::udat_isLenient(self.0) }
    }
    pub fn set_lenient(&mut self, v: bool) {
        // SAFETY: live formatter.
        unsafe { sys::udat_setLenient(self.0, v) }
    }
    pub fn locale(&self, ty: i32) -> Result<Vec<u8>, UErrorCode> {
        let mut st = U_ZERO_ERROR;
        // SAFETY: live formatter; result owned by it.
        let p = unsafe { sys::udat_getLocaleByType(self.0, ty, &mut st) };
        if st > 0 { Err(st) } else { Ok(static_cstr(p)) }
    }
    pub fn tz_id(&self) -> Result<Vec<u8>, UErrorCode> {
        // SAFETY: the calendar is owned by the live formatter.
        let c = unsafe { sys::udat_getCalendar(self.0) };
        fill_u16(|out, cap, st| unsafe { sys::ucal_getTimeZoneID(c, out, cap, st) }).map(|u| from_u16(&u))
    }
    pub fn set_tz(&mut self, tz: &[u16]) -> Result<(), UErrorCode> {
        let mut st = U_ZERO_ERROR;
        // SAFETY: clone of the formatter's calendar, re-adopted by copy, closed.
        unsafe {
            let c = sys::ucal_clone(sys::udat_getCalendar(self.0), &mut st);
            if st > 0 || c.is_null() {
                return Err(st.max(U_ILLEGAL_ARGUMENT_ERROR));
            }
            sys::ucal_setTimeZone(c, tz.as_ptr(), tz.len() as i32, &mut st);
            if st <= 0 {
                sys::udat_setCalendar(self.0, c);
            }
            sys::ucal_close(c);
        }
        if st > 0 { Err(st) } else { Ok(()) }
    }
}

impl Drop for DateFmt {
    fn drop(&mut self) {
        // SAFETY: owned pointer from udat_open/clone, closed exactly once.
        unsafe { sys::udat_close(self.0) }
    }
}

// ---------------------------- transliterators ----------------------------

/// An owned `UTransliterator*`.
pub struct Trans(*mut c_void);

/// A rules parse failure: (status, offset, preContext, postContext).
pub type RulesError = (UErrorCode, i32, Vec<u8>, Vec<u8>);

impl Trans {
    /// `utrans_openU` by ID (`dir` 0 forward, 1 reverse).
    pub fn open(id: &[u16], dir: i32) -> Result<Trans, UErrorCode> {
        let mut pe = UParseError::new();
        let mut st = U_ZERO_ERROR;
        // SAFETY: valid UTF-16 slice; ICU copies what it keeps.
        let t = unsafe { sys::utrans_openU(id.as_ptr(), id.len() as i32, dir, std::ptr::null(), 0, &mut pe, &mut st) };
        if st > 0 || t.is_null() {
            return Err(st.max(U_ILLEGAL_ARGUMENT_ERROR));
        }
        Ok(Trans(t))
    }
    /// `utrans_openU` from rules, under the ID ext/intl uses ("RulesTransPHP").
    pub fn from_rules(rules: &[u16], dir: i32) -> Result<Trans, RulesError> {
        let id: Vec<u16> = "RulesTransPHP".encode_utf16().collect();
        let mut pe = UParseError::new();
        let mut st = U_ZERO_ERROR;
        // SAFETY: valid UTF-16 slices; ICU copies what it keeps.
        let t = unsafe {
            sys::utrans_openU(id.as_ptr(), id.len() as i32, dir, rules.as_ptr(), rules.len() as i32, &mut pe, &mut st)
        };
        if st > 0 || t.is_null() {
            let ctx = |c: &[u16; 16]| from_u16(&c[..c.iter().position(|&u| u == 0).unwrap_or(16)]);
            return Err((st.max(U_ILLEGAL_ARGUMENT_ERROR), pe.offset, ctx(&pe.pre_context), ctx(&pe.post_context)));
        }
        Ok(Trans(t))
    }
    pub fn inverse(&self) -> Result<Trans, UErrorCode> {
        let mut st = U_ZERO_ERROR;
        // SAFETY: live transliterator.
        let t = unsafe { sys::utrans_openInverse(self.0, &mut st) };
        if st > 0 || t.is_null() {
            return Err(st.max(U_ILLEGAL_ARGUMENT_ERROR));
        }
        Ok(Trans(t))
    }
    pub fn try_clone(&self) -> Result<Trans, UErrorCode> {
        let mut st = U_ZERO_ERROR;
        // SAFETY: live transliterator.
        let t = unsafe { sys::utrans_clone(self.0, &mut st) };
        if st > 0 || t.is_null() {
            return Err(st.max(U_ILLEGAL_ARGUMENT_ERROR));
        }
        Ok(Trans(t))
    }
    /// `utrans_getUnicodeID` as UTF-8.
    pub fn id(&self) -> Vec<u8> {
        let mut n = 0i32;
        // SAFETY: live transliterator; the ID is owned by it.
        let p = unsafe { sys::utrans_getUnicodeID(self.0, &mut n) };
        if p.is_null() {
            return Vec::new();
        }
        // SAFETY: ICU reports the ID's length in UChars.
        from_u16(unsafe { std::slice::from_raw_parts(p, n.max(0) as usize) })
    }
    /// `utrans_transUChars` over [start, limit) of `text` (whole string back).
    pub fn transliterate(&self, text: &[u16], start: i32, limit: i32) -> Result<Vec<u8>, UErrorCode> {
        let mut cap = text.len() * 2 + 16;
        loop {
            let mut buf = text.to_vec();
            buf.resize(cap, 0);
            let mut len = text.len() as i32;
            let mut lim = limit;
            let mut st = U_ZERO_ERROR;
            // SAFETY: buf has `cap` UChars; ICU writes at most that many.
            unsafe { sys::utrans_transUChars(self.0, buf.as_mut_ptr(), &mut len, cap as i32, start, &mut lim, &mut st) };
            if st == U_BUFFER_OVERFLOW_ERROR {
                cap = (len.max(0) as usize).max(cap * 2) + 1;
                continue;
            }
            if st > 0 {
                return Err(st);
            }
            buf.truncate(len.max(0) as usize);
            return Ok(from_u16(&buf));
        }
    }
}

impl Drop for Trans {
    fn drop(&mut self) {
        // SAFETY: owned pointer from utrans_open*/clone, closed exactly once.
        unsafe { sys::utrans_close(self.0) }
    }
}

/// `utrans_openIDs`: every registered transliterator ID.
pub fn transliterator_ids() -> Result<Vec<Vec<u8>>, UErrorCode> {
    let mut st = U_ZERO_ERROR;
    // SAFETY: enumeration owned here, closed below.
    let e = unsafe { sys::utrans_openIDs(&mut st) };
    if st > 0 {
        return Err(st);
    }
    let mut out = Vec::new();
    loop {
        let mut n = 0i32;
        // SAFETY: live enumeration; the string is valid until the next call.
        let p = unsafe { sys::uenum_unext(e, &mut n, &mut st) };
        if p.is_null() || st > 0 {
            break;
        }
        // SAFETY: ICU reports the element length in UChars.
        out.push(from_u16(unsafe { std::slice::from_raw_parts(p, n.max(0) as usize) }));
    }
    // SAFETY: closed once.
    unsafe { sys::uenum_close(e) };
    if st > 0 { Err(st) } else { Ok(out) }
}

// ------------------------------ collation ------------------------------

/// An owned `UCollator*`.
pub struct Coll(*mut c_void);

impl Coll {
    pub fn open(locale: &[u8]) -> Result<(Coll, UErrorCode), UErrorCode> {
        let l = cstr(locale);
        let mut st = U_ZERO_ERROR;
        // SAFETY: valid C string.
        let c = unsafe { sys::ucol_open(l.as_ptr(), &mut st) };
        if st > 0 || c.is_null() {
            return Err(st.max(U_ILLEGAL_ARGUMENT_ERROR));
        }
        Ok((Coll(c), st))
    }
    /// `ucol_strcoll`: -1 / 0 / 1.
    pub fn compare(&self, a: &[u16], b: &[u16]) -> i32 {
        // SAFETY: live collator, valid slices.
        unsafe { sys::ucol_strcoll(self.0, a.as_ptr(), a.len() as i32, b.as_ptr(), b.len() as i32) }
    }
    pub fn attr(&self, attr: i32) -> Result<i32, UErrorCode> {
        let mut st = U_ZERO_ERROR;
        // SAFETY: live collator.
        let v = unsafe { sys::ucol_getAttribute(self.0, attr, &mut st) };
        if st > 0 { Err(st) } else { Ok(v) }
    }
    pub fn set_attr(&mut self, attr: i32, v: i32) -> Result<(), UErrorCode> {
        let mut st = U_ZERO_ERROR;
        // SAFETY: live collator.
        unsafe { sys::ucol_setAttribute(self.0, attr, v, &mut st) };
        if st > 0 { Err(st) } else { Ok(()) }
    }
    pub fn strength(&self) -> i32 {
        // SAFETY: live collator.
        unsafe { sys::ucol_getStrength(self.0) }
    }
    pub fn set_strength(&mut self, v: i32) {
        // SAFETY: live collator.
        unsafe { sys::ucol_setStrength(self.0, v) }
    }
    /// `ucol_getSortKey` (without the trailing NUL, as PHP returns it).
    pub fn sort_key(&self, s: &[u16]) -> Vec<u8> {
        let mut buf = vec![0u8; 64 + s.len() * 4];
        // SAFETY: live collator, sized output buffer (retried at full size).
        let mut n = unsafe { sys::ucol_getSortKey(self.0, s.as_ptr(), s.len() as i32, buf.as_mut_ptr(), buf.len() as i32) };
        if n as usize > buf.len() {
            buf = vec![0u8; n as usize];
            // SAFETY: as above.
            n = unsafe { sys::ucol_getSortKey(self.0, s.as_ptr(), s.len() as i32, buf.as_mut_ptr(), buf.len() as i32) };
        }
        buf.truncate((n.max(1) - 1) as usize);
        buf
    }
    pub fn locale(&self, ty: i32) -> Result<Vec<u8>, UErrorCode> {
        let mut st = U_ZERO_ERROR;
        // SAFETY: live collator; result owned by it.
        let p = unsafe { sys::ucol_getLocaleByType(self.0, ty, &mut st) };
        if st > 0 { Err(st) } else { Ok(static_cstr(p)) }
    }
}

impl Drop for Coll {
    fn drop(&mut self) {
        // SAFETY: owned pointer from ucol_open, closed exactly once.
        unsafe { sys::ucol_close(self.0) }
    }
}
