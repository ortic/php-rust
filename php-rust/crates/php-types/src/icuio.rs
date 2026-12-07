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
pub const U_MISSING_RESOURCE_ERROR: UErrorCode = 2;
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

/// A `UParseError` as (line, offset, pre-context, post-context), UTF-8.
pub type ParseErr = (i32, i32, Vec<u8>, Vec<u8>);

impl UParseError {
    fn parts(&self) -> ParseErr {
        let ctx = |c: &[u16; 16]| from_u16(&c[..c.iter().position(|&u| u == 0).unwrap_or(16)]);
        (self.line, self.offset, ctx(&self.pre_context), ctx(&self.post_context))
    }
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
    fn unorm2_getNFCInstance(st: *mut UErrorCode) -> *const c_void;
    fn unorm2_getNFDInstance(st: *mut UErrorCode) -> *const c_void;
    fn unorm2_getNFKCInstance(st: *mut UErrorCode) -> *const c_void;
    fn unorm2_getNFKDInstance(st: *mut UErrorCode) -> *const c_void;
    fn unorm2_getNFKCCasefoldInstance(st: *mut UErrorCode) -> *const c_void;
    fn unorm2_normalize(n: *const c_void, s: *const u16, len: i32, d: *mut u16, cap: i32, st: *mut UErrorCode) -> i32;
    fn unorm2_isNormalized(n: *const c_void, s: *const u16, len: i32, st: *mut UErrorCode) -> bool;
    fn unorm2_getRawDecomposition(n: *const c_void, c: i32, d: *mut u16, cap: i32, st: *mut UErrorCode) -> i32;
    fn uidna_openUTS46(options: u32, st: *mut UErrorCode) -> *mut c_void;
    fn uidna_close(i: *mut c_void);
    fn uidna_nameToASCII_UTF8(i: *const c_void, n: *const c_char, len: i32, d: *mut c_char, cap: i32, info: *mut IdnaInfo, st: *mut UErrorCode) -> i32;
    fn uidna_nameToUnicodeUTF8(i: *const c_void, n: *const c_char, len: i32, d: *mut c_char, cap: i32, info: *mut IdnaInfo, st: *mut UErrorCode) -> i32;
    fn ucnv_open(name: *const c_char, st: *mut UErrorCode) -> *mut c_void;
    fn ucnv_close(c: *mut c_void);
    fn ucnv_clone(c: *const c_void, st: *mut UErrorCode) -> *mut c_void;
    fn ucnv_getName(c: *const c_void, st: *mut UErrorCode) -> *const c_char;
    fn ucnv_getType(c: *const c_void) -> i32;
    fn ucnv_getSubstChars(c: *const c_void, out: *mut c_char, len: *mut i8, st: *mut UErrorCode);
    fn ucnv_setSubstChars(c: *mut c_void, s: *const c_char, len: i8, st: *mut UErrorCode);
    fn ucnv_toUChars(c: *mut c_void, d: *mut u16, cap: i32, s: *const c_char, len: i32, st: *mut UErrorCode) -> i32;
    fn ucnv_fromUChars(c: *mut c_void, d: *mut c_char, cap: i32, s: *const u16, len: i32, st: *mut UErrorCode) -> i32;
    fn ucnv_toUnicode(c: *mut c_void, t: *mut *mut u16, tl: *const u16, s: *mut *const c_char, sl: *const c_char, off: *mut i32, flush: bool, st: *mut UErrorCode);
    fn ucnv_fromUnicode(c: *mut c_void, t: *mut *mut c_char, tl: *const c_char, s: *mut *const u16, sl: *const u16, off: *mut i32, flush: bool, st: *mut UErrorCode);
    fn ucnv_resetToUnicode(c: *mut c_void);
    fn ucnv_resetFromUnicode(c: *mut c_void);
    fn ucnv_setToUCallBack(c: *mut c_void, f: ToUCb, ctx: *const c_void, of: *mut Option<ToUCb>, oc: *mut *const c_void, st: *mut UErrorCode);
    fn ucnv_setFromUCallBack(c: *mut c_void, f: FromUCb, ctx: *const c_void, of: *mut Option<FromUCb>, oc: *mut *const c_void, st: *mut UErrorCode);
    fn ucnv_countAvailable() -> i32;
    fn ucnv_getAvailableName(i: i32) -> *const c_char;
    fn ucnv_countAliases(name: *const c_char, st: *mut UErrorCode) -> u16;
    fn ucnv_getAlias(name: *const c_char, i: u16, st: *mut UErrorCode) -> *const c_char;
    fn ucnv_countStandards() -> u16;
    fn ucnv_getStandard(i: u16, st: *mut UErrorCode) -> *const c_char;
    fn uloc_addLikelySubtags(loc: *const c_char, out: *mut c_char, cap: i32, st: *mut UErrorCode) -> i32;
    fn uloc_minimizeSubtags(loc: *const c_char, out: *mut c_char, cap: i32, st: *mut UErrorCode) -> i32;
    fn ulistfmt_openForType(loc: *const c_char, ty: i32, width: i32, st: *mut UErrorCode) -> *mut c_void;
    fn ulistfmt_close(f: *mut c_void);
    fn ulistfmt_format(f: *const c_void, strs: *const *const u16, lens: *const i32, n: i32, out: *mut u16, cap: i32, st: *mut UErrorCode) -> i32;
    fn udatpg_open(loc: *const c_char, st: *mut UErrorCode) -> *mut c_void;
    fn udatpg_clone(g: *const c_void, st: *mut UErrorCode) -> *mut c_void;
    fn udatpg_close(g: *mut c_void);
    fn udatpg_getBestPattern(g: *mut c_void, sk: *const u16, len: i32, out: *mut u16, cap: i32, st: *mut UErrorCode) -> i32;
    fn ures_open(path: *const c_char, loc: *const c_char, st: *mut UErrorCode) -> *mut c_void;
    fn ures_openDirect(path: *const c_char, loc: *const c_char, st: *mut UErrorCode) -> *mut c_void;
    fn ures_close(r: *mut c_void);
    fn ures_getSize(r: *const c_void) -> i32;
    fn ures_getType(r: *const c_void) -> i32;
    fn ures_getKey(r: *const c_void) -> *const c_char;
    fn ures_getByIndex(r: *const c_void, i: i32, fill: *mut c_void, st: *mut UErrorCode) -> *mut c_void;
    fn ures_getByKey(r: *const c_void, k: *const c_char, fill: *mut c_void, st: *mut UErrorCode) -> *mut c_void;
    fn ures_getString(r: *const c_void, len: *mut i32, st: *mut UErrorCode) -> *const u16;
    fn ures_getBinary(r: *const c_void, len: *mut i32, st: *mut UErrorCode) -> *const u8;
    fn ures_getInt(r: *const c_void, st: *mut UErrorCode) -> i32;
    fn ures_getIntVector(r: *const c_void, len: *mut i32, st: *mut UErrorCode) -> *const i32;
    fn ures_getLocaleByType(r: *const c_void, ty: i32, st: *mut UErrorCode) -> *const c_char;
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
    fn udat_parseCalendar(f: *const c_void, cal: *mut c_void, t: *const u16, len: i32, pp: *mut i32, st: *mut UErrorCode);
    fn ucal_open(tz: *const u16, tzl: i32, loc: *const c_char, ty: i32, st: *mut UErrorCode) -> *mut c_void;
    fn ucal_clone(c: *const c_void, st: *mut UErrorCode) -> *mut c_void;
    fn ucal_close(c: *mut c_void);
    fn ucal_setTimeZone(c: *mut c_void, tz: *const u16, tzl: i32, st: *mut UErrorCode);
    fn ucal_getTimeZoneID(c: *const c_void, out: *mut u16, cap: i32, st: *mut UErrorCode) -> i32;
    fn ucal_clear(c: *mut c_void);
    fn ucal_setDateTime(c: *mut c_void, y: i32, m: i32, d: i32, h: i32, mi: i32, s: i32, st: *mut UErrorCode);
    fn ucal_getMillis(c: *const c_void, st: *mut UErrorCode) -> f64;
    fn ucal_get(c: *const c_void, f: i32, st: *mut UErrorCode) -> i32;
    fn ucal_set(c: *mut c_void, f: i32, v: i32);
    fn ucal_add(c: *mut c_void, f: i32, v: i32, st: *mut UErrorCode);
    fn ucal_roll(c: *mut c_void, f: i32, v: i32, st: *mut UErrorCode);
    fn ucal_clearField(c: *mut c_void, f: i32);
    fn ucal_isSet(c: *const c_void, f: i32) -> bool;
    fn ucal_setMillis(c: *mut c_void, ms: f64, st: *mut UErrorCode);
    fn ucal_getLimit(c: *const c_void, f: i32, ty: i32, st: *mut UErrorCode) -> i32;
    fn ucal_getAttribute(c: *const c_void, a: i32) -> i32;
    fn ucal_setAttribute(c: *mut c_void, a: i32, v: i32);
    fn ucal_getFieldDifference(c: *mut c_void, target: f64, f: i32, st: *mut UErrorCode) -> i32;
    fn ucal_inDaylightTime(c: *const c_void, st: *mut UErrorCode) -> bool;
    fn ucal_isWeekend(c: *const c_void, d: f64, st: *mut UErrorCode) -> bool;
    fn ucal_getDayOfWeekType(c: *const c_void, dow: i32, st: *mut UErrorCode) -> i32;
    fn ucal_getWeekendTransition(c: *const c_void, dow: i32, st: *mut UErrorCode) -> i32;
    fn ucal_equivalentTo(a: *const c_void, b: *const c_void) -> bool;
    fn ucal_getType(c: *const c_void, st: *mut UErrorCode) -> *const c_char;
    fn ucal_getLocaleByType(c: *const c_void, ty: i32, st: *mut UErrorCode) -> *const c_char;
    fn ucal_getGregorianChange(c: *const c_void, st: *mut UErrorCode) -> f64;
    fn ucal_setGregorianChange(c: *mut c_void, d: f64, st: *mut UErrorCode);
    fn ucal_getNow() -> f64;
    fn ucal_getKeywordValuesForLocale(key: *const c_char, loc: *const c_char, common: bool, st: *mut UErrorCode) -> *mut c_void;
    fn ucal_countAvailable() -> i32;
    fn ucal_getAvailable(i: i32) -> *const c_char;
    fn uenum_next(e: *mut c_void, len: *mut i32, st: *mut UErrorCode) -> *const c_char;
    fn ucal_getDefaultTimeZone(out: *mut u16, cap: i32, st: *mut UErrorCode) -> i32;
    fn ucal_getCanonicalTimeZoneID(id: *const u16, len: i32, out: *mut u16, cap: i32, sys: *mut bool, st: *mut UErrorCode) -> i32;
    fn u_isalnum(c: i32) -> i8;
    fn u_isalpha(c: i32) -> i8;
    fn u_isbase(c: i32) -> i8;
    fn u_isblank(c: i32) -> i8;
    fn u_iscntrl(c: i32) -> i8;
    fn u_isdefined(c: i32) -> i8;
    fn u_isdigit(c: i32) -> i8;
    fn u_isgraph(c: i32) -> i8;
    fn u_isIDIgnorable(c: i32) -> i8;
    fn u_isIDPart(c: i32) -> i8;
    fn u_isIDStart(c: i32) -> i8;
    fn u_isISOControl(c: i32) -> i8;
    fn u_isJavaIDPart(c: i32) -> i8;
    fn u_isJavaIDStart(c: i32) -> i8;
    fn u_isJavaSpaceChar(c: i32) -> i8;
    fn u_islower(c: i32) -> i8;
    fn u_isMirrored(c: i32) -> i8;
    fn u_isprint(c: i32) -> i8;
    fn u_ispunct(c: i32) -> i8;
    fn u_isspace(c: i32) -> i8;
    fn u_istitle(c: i32) -> i8;
    fn u_isUAlphabetic(c: i32) -> i8;
    fn u_isULowercase(c: i32) -> i8;
    fn u_isupper(c: i32) -> i8;
    fn u_isUUppercase(c: i32) -> i8;
    fn u_isUWhiteSpace(c: i32) -> i8;
    fn u_isWhitespace(c: i32) -> i8;
    fn u_isxdigit(c: i32) -> i8;
    fn u_hasBinaryProperty(c: i32, which: i32) -> i8;
    fn u_charDigitValue(c: i32) -> i32;
    fn u_charDirection(c: i32) -> i32;
    fn u_charType(c: i32) -> i8;
    fn ublock_getCode(c: i32) -> i32;
    fn u_getCombiningClass(c: i32) -> u8;
    fn u_getIntPropertyValue(c: i32, which: i32) -> i32;
    fn u_digit(c: i32, radix: i8) -> i32;
    fn u_tolower(c: i32) -> i32;
    fn u_toupper(c: i32) -> i32;
    fn u_totitle(c: i32) -> i32;
    fn u_foldCase(c: i32, options: u32) -> i32;
    fn u_charMirror(c: i32) -> i32;
    fn u_getBidiPairedBracket(c: i32) -> i32;
    fn u_charName(c: i32, choice: i32, out: *mut c_char, cap: i32, st: *mut UErrorCode) -> i32;
    fn u_getFC_NFKC_Closure(c: i32, out: *mut u16, cap: i32, st: *mut UErrorCode) -> i32;
    fn u_getNumericValue(c: i32) -> f64;
    fn u_charAge(c: i32, out: *mut u8);
    fn u_getUnicodeVersion(out: *mut u8);
    fn u_charFromName(choice: i32, name: *const c_char, st: *mut UErrorCode) -> i32;
    fn u_forDigit(digit: i32, radix: i8) -> i32;
    fn u_getIntPropertyMaxValue(which: i32) -> i32;
    fn u_getIntPropertyMinValue(which: i32) -> i32;
    fn u_getPropertyEnum(alias: *const c_char) -> i32;
    fn u_getPropertyName(prop: i32, choice: i32) -> *const c_char;
    fn u_getPropertyValueEnum(prop: i32, alias: *const c_char) -> i32;
    fn u_getPropertyValueName(prop: i32, value: i32, choice: i32) -> *const c_char;
    fn u_enumCharTypes(cb: extern "C" fn(*const c_void, i32, i32, i32) -> i8, ctx: *const c_void);
    fn uspoof_open(st: *mut UErrorCode) -> *mut c_void;
    fn uspoof_clone(sc: *const c_void, st: *mut UErrorCode) -> *mut c_void;
    fn uspoof_close(sc: *mut c_void);
    fn uspoof_setChecks(sc: *mut c_void, checks: i32, st: *mut UErrorCode);
    fn uspoof_setAllowedLocales(sc: *mut c_void, locales: *const c_char, st: *mut UErrorCode);
    fn uspoof_setRestrictionLevel(sc: *mut c_void, level: i32);
    fn uspoof_setAllowedChars(sc: *mut c_void, set: *const c_void, st: *mut UErrorCode);
    fn uspoof_check2UTF8(sc: *const c_void, id: *const c_char, len: i32, res: *mut c_void, st: *mut UErrorCode) -> i32;
    fn uspoof_areConfusableUTF8(sc: *const c_void, a: *const c_char, al: i32, b: *const c_char, bl: i32, st: *mut UErrorCode) -> i32;
    fn uset_openPatternOptions(pat: *const u16, len: i32, options: u32, st: *mut UErrorCode) -> *mut c_void;
    fn uset_close(set: *mut c_void);
    fn ubrk_open(ty: i32, loc: *const c_char, text: *const u16, len: i32, st: *mut UErrorCode) -> *mut c_void;
    fn ubrk_openRules(rules: *const u16, len: i32, text: *const u16, tlen: i32, pe: *mut UParseError, st: *mut UErrorCode) -> *mut c_void;
    fn ubrk_openBinaryRules(bin: *const u8, len: i32, text: *const u16, tlen: i32, st: *mut UErrorCode) -> *mut c_void;
    fn ubrk_close(bi: *mut c_void);
    fn ubrk_setUText(bi: *mut c_void, ut: *mut c_void, st: *mut UErrorCode);
    fn ubrk_first(bi: *mut c_void) -> i32;
    fn ubrk_next(bi: *mut c_void) -> i32;
    fn ubrk_getRuleStatusVec(bi: *mut c_void, out: *mut i32, cap: i32, st: *mut UErrorCode) -> i32;
    fn ubrk_getBinaryRules(bi: *mut c_void, out: *mut u8, cap: i32, st: *mut UErrorCode) -> i32;
    fn ubrk_getLocaleByType(bi: *const c_void, ty: i32, st: *mut UErrorCode) -> *const c_char;
    fn utext_openUTF8(ut: *mut c_void, s: *const c_char, len: i64, st: *mut UErrorCode) -> *mut c_void;
    fn utext_close(ut: *mut c_void) -> *mut c_void;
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
    /// unum_applyPattern; a failure carries ICU's parse error position.
    pub fn set_pattern(&mut self, pat: &[u16]) -> Result<(), (UErrorCode, ParseErr)> {
        let mut st = U_ZERO_ERROR;
        let mut pe = UParseError::new();
        // SAFETY: live formatter; ICU copies the pattern.
        unsafe { sys::unum_applyPattern(self.0, false, pat.as_ptr(), pat.len() as i32, &mut pe, &mut st) };
        if st > 0 { Err((st, pe.parts())) } else { Ok(()) }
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
    /// datefmt_ctor: `udat_open` with the styles (ICU only uses the pattern for
    /// `UDAT_PATTERN`), then a non-empty pattern is applied as a localized one,
    /// so the formatter keeps the styled one's locale.
    /// `gregorian` swaps in a Gregorian calendar like IntlDateFormatter::GREGORIAN.
    pub fn open(date: i32, time: i32, locale: &[u8], tz: &[u16], pattern: Option<&[u16]>, gregorian: bool) -> Result<DateFmt, UErrorCode> {
        let l = cstr(locale);
        let mut st = U_ZERO_ERROR;
        let (pp, pl) = match pattern {
            Some(p) if !p.is_empty() => (p.as_ptr(), p.len() as i32),
            _ => (std::ptr::null(), 0),
        };
        // SAFETY: slices outlive the call; ICU copies what it keeps.
        let f = unsafe { sys::udat_open(time, date, l.as_ptr(), tz.as_ptr(), tz.len() as i32, pp, pl, &mut st) };
        if st <= 0 && !f.is_null() && pl > 0 {
            // SAFETY: live formatter; ICU copies the pattern.
            unsafe { sys::udat_applyPattern(f, true, pp, pl) };
        }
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
    /// A clone of the formatter's calendar (getCalendarObject).
    pub fn calendar(&self) -> Result<Cal, UErrorCode> {
        let mut st = U_ZERO_ERROR;
        // SAFETY: the calendar is owned by the live formatter; the clone is ours.
        let c = unsafe { sys::ucal_clone(sys::udat_getCalendar(self.0), &mut st) };
        if st > 0 || c.is_null() { Err(st.max(U_ILLEGAL_ARGUMENT_ERROR)) } else { Ok(Cal(c)) }
    }
    /// `udat_setCalendar`: the formatter keeps its own copy.
    pub fn adopt_calendar(&mut self, c: &Cal) {
        // SAFETY: both live; ICU copies the calendar.
        unsafe { sys::udat_setCalendar(self.0, c.0) }
    }
    /// `udat_parseCalendar` into the formatter's OWN calendar, like ext/intl
    /// (fields the text lacks keep their previous values).
    pub fn parse_calendar(&mut self, text: &[u16], pos: &mut i32) -> Result<(), UErrorCode> {
        let mut st = U_ZERO_ERROR;
        // SAFETY: live formatter; its calendar is mutated in place as ext/intl does.
        unsafe {
            let c = sys::udat_getCalendar(self.0) as *mut c_void;
            sys::udat_parseCalendar(self.0, c, text.as_ptr(), text.len() as i32, pos, &mut st);
        }
        if st > 0 { Err(st) } else { Ok(()) }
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

// -------------------------------- IntlChar --------------------------------

/// What an IntlChar operation on one code point yields.
pub enum UcharOut {
    Bool(bool),
    Int(i64),
    /// A code point (the caller mirrors the argument's int/string form).
    Cp(i32),
    Str(Vec<u8>),
    Float(f64),
    Version([u8; 4]),
    /// The operation's "no result" (false in PHP).
    Fail,
}

const UCHAR_IS: [unsafe extern "C" fn(i32) -> i8; 28] = [
        sys::u_isalnum,
        sys::u_isalpha,
        sys::u_isbase,
        sys::u_isblank,
        sys::u_iscntrl,
        sys::u_isdefined,
        sys::u_isdigit,
        sys::u_isgraph,
        sys::u_isIDIgnorable,
        sys::u_isIDPart,
        sys::u_isIDStart,
        sys::u_isISOControl,
        sys::u_isJavaIDPart,
        sys::u_isJavaIDStart,
        sys::u_isJavaSpaceChar,
        sys::u_islower,
        sys::u_isMirrored,
        sys::u_isprint,
        sys::u_ispunct,
        sys::u_isspace,
        sys::u_istitle,
        sys::u_isUAlphabetic,
        sys::u_isULowercase,
        sys::u_isupper,
        sys::u_isUUppercase,
        sys::u_isUWhiteSpace,
        sys::u_isWhitespace,
        sys::u_isxdigit,
];

/// IntlChar's code-point operations; `op` numbers are shared with
/// lower/prelude/intl.php (0..27 the is* family in declaration order).
pub fn uchar_op(op: i64, c: i32, a: i64) -> UcharOut {
    use UcharOut::*;
    // SAFETY: plain ICU property lookups on a validated code point.
    unsafe {
        match op {
            0..=27 => Bool(UCHAR_IS[op as usize](c) != 0),
            40 => Bool(sys::u_hasBinaryProperty(c, a as i32) != 0),
            41 => Int(sys::u_charDigitValue(c) as i64),
            42 => Int(sys::u_charDirection(c) as i64),
            43 => Int(sys::u_charType(c) as i64),
            44 => Int(sys::ublock_getCode(c) as i64),
            45 => Int(sys::u_getCombiningClass(c) as i64),
            46 => Int(sys::u_getIntPropertyValue(c, a as i32) as i64),
            47 => match sys::u_digit(c, a as i8) {
                -1 => Fail,
                d => Int(d as i64),
            },
            50 => Cp(sys::u_tolower(c)),
            51 => Cp(sys::u_toupper(c)),
            52 => Cp(sys::u_totitle(c)),
            53 => Cp(sys::u_foldCase(c, a as u32)),
            54 => Cp(sys::u_charMirror(c)),
            55 => Cp(sys::u_getBidiPairedBracket(c)),
            // ext/intl's NULL preflight rejects a choice outside UCharNameChoice.
            60 if !(0..4).contains(&a) => Fail,
            60 => fill_c(|out, cap, st| sys::u_charName(c, a as i32, out, cap, st)).map_or(Fail, Str),
            61 => fill_u16(|out, cap, st| sys::u_getFC_NFKC_Closure(c, out, cap, st)).map_or(Fail, |u| Str(from_u16(&u))),
            62 => Float(sys::u_getNumericValue(c)),
            63 => {
                let mut v = [0u8; 4];
                sys::u_charAge(c, v.as_mut_ptr());
                Version(v)
            }
            _ => Fail,
        }
    }
}

pub fn unicode_version() -> [u8; 4] {
    let mut v = [0u8; 4];
    // SAFETY: 4-byte UVersionInfo out.
    unsafe { sys::u_getUnicodeVersion(v.as_mut_ptr()) };
    v
}

/// `u_charFromName`: the code point, or the failure status.
pub fn char_from_name(name: &[u8], choice: i32) -> Result<i32, UErrorCode> {
    let n = cstr(name);
    let mut st = U_ZERO_ERROR;
    // SAFETY: valid C string.
    let c = unsafe { sys::u_charFromName(choice, n.as_ptr(), &mut st) };
    if st > 0 { Err(st) } else { Ok(c) }
}

/// The non-code-point IntlChar lookups: 0 forDigit(a, b), 1 max value(a),
/// 2 min value(a), 3 property enum(name), 4 property name(a, b) (None when
/// ICU has none), 5 property value enum(a, name), 6 property value name(a, b, c).
pub fn uchar_prop(op: i64, a: i32, b: i32, c: i32, name: &[u8]) -> Option<UcharOut> {
    let n = cstr(name);
    // SAFETY: ICU lookups; returned names are static strings.
    unsafe {
        Some(match op {
            0 => UcharOut::Int(sys::u_forDigit(a, b as i8) as i64),
            1 => UcharOut::Int(sys::u_getIntPropertyMaxValue(a) as i64),
            2 => UcharOut::Int(sys::u_getIntPropertyMinValue(a) as i64),
            3 => UcharOut::Int(sys::u_getPropertyEnum(n.as_ptr()) as i64),
            4 => {
                let p = sys::u_getPropertyName(a, b);
                if p.is_null() { return None; }
                UcharOut::Str(static_cstr(p))
            }
            5 => UcharOut::Int(sys::u_getPropertyValueEnum(a, n.as_ptr()) as i64),
            _ => {
                let p = sys::u_getPropertyValueName(a, b, c);
                if p.is_null() { return None; }
                UcharOut::Str(static_cstr(p))
            }
        })
    }
}

extern "C" fn collect_types(ctx: *const c_void, start: i32, limit: i32, ty: i32) -> i8 {
    // SAFETY: ctx is the &mut Vec passed by char_type_ranges for this call only.
    let v = unsafe { &mut *(ctx as *mut Vec<(i32, i32, i32)>) };
    v.push((start, limit, ty));
    1
}

/// `u_enumCharTypes`: every (start, limit, general category) range.
pub fn char_type_ranges() -> Vec<(i32, i32, i32)> {
    let mut v: Vec<(i32, i32, i32)> = Vec::new();
    // SAFETY: the callback only runs during this call; ctx outlives it.
    unsafe { sys::u_enumCharTypes(collect_types, &mut v as *mut _ as *const c_void) };
    v
}

// ------------------------------ Spoofchecker ------------------------------

/// An owned `USpoofChecker*`.
pub struct Spoof(*mut c_void);

fn st_result(st: UErrorCode) -> Result<(), UErrorCode> {
    if st > 0 { Err(st) } else { Ok(()) }
}

impl Spoof {
    pub fn open() -> Result<Spoof, UErrorCode> {
        let mut st = U_ZERO_ERROR;
        // SAFETY: plain constructor.
        let p = unsafe { sys::uspoof_open(&mut st) };
        if st > 0 || p.is_null() {
            return Err(st.max(U_ILLEGAL_ARGUMENT_ERROR));
        }
        Ok(Spoof(p))
    }
    pub fn try_clone(&self) -> Result<Spoof, UErrorCode> {
        let mut st = U_ZERO_ERROR;
        // SAFETY: live checker.
        let p = unsafe { sys::uspoof_clone(self.0, &mut st) };
        if st > 0 || p.is_null() {
            return Err(st.max(U_ILLEGAL_ARGUMENT_ERROR));
        }
        Ok(Spoof(p))
    }
    /// `uspoof_check2UTF8` on the raw bytes → the failed-check bits.
    pub fn check(&self, text: &[u8]) -> Result<i32, UErrorCode> {
        let mut st = U_ZERO_ERROR;
        // SAFETY: live checker; the byte slice is read with its length.
        let r = unsafe {
            sys::uspoof_check2UTF8(self.0, text.as_ptr() as *const c_char, text.len() as i32, std::ptr::null_mut(), &mut st)
        };
        st_result(st).map(|_| r)
    }
    pub fn confusable(&self, a: &[u8], b: &[u8]) -> Result<i32, UErrorCode> {
        let mut st = U_ZERO_ERROR;
        // SAFETY: live checker; slices read with their lengths.
        let r = unsafe {
            sys::uspoof_areConfusableUTF8(
                self.0, a.as_ptr() as *const c_char, a.len() as i32, b.as_ptr() as *const c_char, b.len() as i32, &mut st,
            )
        };
        st_result(st).map(|_| r)
    }
    pub fn set_checks(&mut self, checks: i32) -> Result<(), UErrorCode> {
        let mut st = U_ZERO_ERROR;
        // SAFETY: live checker.
        unsafe { sys::uspoof_setChecks(self.0, checks, &mut st) };
        st_result(st)
    }
    pub fn set_locales(&mut self, locales: &[u8]) -> Result<(), UErrorCode> {
        let l = cstr(locales);
        let mut st = U_ZERO_ERROR;
        // SAFETY: live checker, C string.
        unsafe { sys::uspoof_setAllowedLocales(self.0, l.as_ptr(), &mut st) };
        st_result(st)
    }
    pub fn set_level(&mut self, level: i32) {
        // SAFETY: live checker.
        unsafe { sys::uspoof_setRestrictionLevel(self.0, level) }
    }
    /// `uset_openPatternOptions` + `uspoof_setAllowedChars`; `Err` = bad pattern.
    pub fn set_chars(&mut self, pattern: &[u16], options: u32) -> Result<(), UErrorCode> {
        let mut st = U_ZERO_ERROR;
        // SAFETY: set opened and closed here; the checker copies it.
        unsafe {
            let set = sys::uset_openPatternOptions(pattern.as_ptr(), pattern.len() as i32, options, &mut st);
            if st > 0 || set.is_null() {
                return Err(st.max(U_ILLEGAL_ARGUMENT_ERROR));
            }
            sys::uspoof_setAllowedChars(self.0, set, &mut st);
            sys::uset_close(set);
        }
        st_result(st)
    }
}

impl Drop for Spoof {
    fn drop(&mut self) {
        // SAFETY: owned pointer from uspoof_open/clone, closed exactly once.
        unsafe { sys::uspoof_close(self.0) }
    }
}

// ---------------------------- MessageFormatter ----------------------------

#[repr(C)]
struct PhprMsgArg {
    kind: i32,
    d: f64,
    i: i64,
    s: *const u16,
    slen: i32,
}

// The C++ shim (src/icu_msg.cpp, built by build.rs): unversioned names.
unsafe extern "C" {
    fn phpr_msg_open(pat: *const u16, len: i32, loc: *const c_char, pe: *mut UParseError, st: *mut UErrorCode) -> *mut c_void;
    fn phpr_msg_close(m: *mut c_void);
    fn phpr_msg_clone(m: *const c_void) -> *mut c_void;
    fn phpr_msg_apply(m: *mut c_void, pat: *const u16, len: i32, line: *mut i32, off: *mut i32, st: *mut UErrorCode);
    fn phpr_msg_locale(m: *const c_void) -> *const c_char;
    fn phpr_msg_args(m: *const c_void, names: *mut u16, cap: i32, used: *mut i32, kinds: *mut i32, maxn: i32, st: *mut UErrorCode) -> i32;
    fn phpr_msg_format(m: *const c_void, names: *const u16, nl: i32, a: *const PhprMsgArg, n: i32, out: *mut u16, cap: i32, st: *mut UErrorCode) -> i32;
    fn phpr_msg_parse(m: *const c_void, t: *const u16, len: i32, count: *mut i32, st: *mut UErrorCode) -> *mut PhprMsgArg;
    fn phpr_msg_parse_free(a: *mut PhprMsgArg, n: i32);
    fn phpr_msg_set_tz(m: *mut c_void, id: *const u16, len: i32);
    fn phpr_cal_is_leap(cal: *mut c_void, year: i32) -> i32;
    fn phpr_brk_rules(bi: *mut c_void, out: *mut u16, cap: i32, st: *mut UErrorCode) -> i32;
    fn phpr_tz_info(id: *const u16, len: i32, date: f64, local: i32, info: *mut i32, out: *mut u16, cap: i32, st: *mut UErrorCode) -> i32;
    fn phpr_tz_display(id: *const u16, len: i32, dl: i32, style: i32, loc: *const c_char, out: *mut u16, cap: i32, st: *mut UErrorCode) -> i32;
    fn phpr_tz_same(a: *const u16, al: i32, b: *const u16, bl: i32) -> i32;
    fn phpr_tz_str(op: i32, id: *const u16, len: i32, n: i32, region: *const c_char, flag: *mut i32, out: *mut u16, cap: i32, st: *mut UErrorCode) -> i32;
    fn phpr_tz_enum(kind: i32, region: *const c_char, offset: i32, ty: i32, has_offset: i32, out: *mut u16, cap: i32, st: *mut UErrorCode) -> i32;
}

/// A MessageFormat argument or parse result (kinds of the C++ shim).
pub enum MsgArg {
    Str(Vec<u16>),
    Double(f64),
    Int32(i32),
    Int64(i64),
    /// UDate millis.
    Date(f64),
}

/// An owned `icu::MessageFormat*`.
pub struct MsgFmt(*mut c_void);

impl MsgFmt {
    /// On failure: the status and ICU's parse error (line, offset, contexts).
    pub fn open(pattern: &[u16], locale: &[u8]) -> Result<(MsgFmt, UErrorCode), (UErrorCode, ParseErr)> {
        let l = cstr(locale);
        let mut st = U_ZERO_ERROR;
        let mut pe = UParseError::new();
        // SAFETY: slices valid for the call; the shim copies them.
        let m = unsafe { phpr_msg_open(pattern.as_ptr(), pattern.len() as i32, l.as_ptr(), &mut pe, &mut st) };
        if st > 0 || m.is_null() {
            return Err((st.max(U_ILLEGAL_ARGUMENT_ERROR), pe.parts()));
        }
        Ok((MsgFmt(m), st))
    }
    pub fn try_clone(&self) -> Result<MsgFmt, UErrorCode> {
        // SAFETY: live formatter.
        let m = unsafe { phpr_msg_clone(self.0) };
        if m.is_null() { Err(U_ILLEGAL_ARGUMENT_ERROR) } else { Ok(MsgFmt(m)) }
    }
    /// `applyPattern`; `Err((status, line, offset))`.
    pub fn apply(&mut self, pattern: &[u16]) -> Result<(), (UErrorCode, i32, i32)> {
        let (mut line, mut off, mut st) = (0, 0, U_ZERO_ERROR);
        // SAFETY: live formatter, valid slice.
        unsafe { phpr_msg_apply(self.0, pattern.as_ptr(), pattern.len() as i32, &mut line, &mut off, &mut st) };
        if st > 0 { Err((st, line, off)) } else { Ok(()) }
    }
    pub fn locale(&self) -> Vec<u8> {
        // SAFETY: the name is owned by the formatter's Locale.
        static_cstr(unsafe { phpr_msg_locale(self.0) })
    }
    /// The pattern's arguments: (name, kind) in first-occurrence order.
    pub fn arg_kinds(&self) -> Result<Vec<(Vec<u8>, i32)>, UErrorCode> {
        let (mut cap, mut maxn) = (1024usize, 64usize);
        loop {
            let mut names = vec![0u16; cap];
            let mut kinds = vec![0i32; maxn];
            let (mut used, mut st) = (0i32, U_ZERO_ERROR);
            // SAFETY: sized buffers; the shim reports overflow as -1.
            let n = unsafe {
                phpr_msg_args(self.0, names.as_mut_ptr(), cap as i32, &mut used, kinds.as_mut_ptr(), maxn as i32, &mut st)
            };
            if st > 0 {
                return Err(st);
            }
            if n < 0 {
                cap *= 4;
                maxn *= 4;
                continue;
            }
            let mut out = Vec::new();
            let mut it = names[..used as usize].split(|&u| u == 0);
            for k in kinds.iter().take(n as usize) {
                out.push((from_u16(it.next().unwrap_or(&[])), *k));
            }
            return Ok(out);
        }
    }
    pub fn format(&self, names: &[Vec<u16>], args: &[MsgArg]) -> Result<Vec<u8>, UErrorCode> {
        let mut joined: Vec<u16> = Vec::new();
        for n in names {
            joined.extend_from_slice(n);
            joined.push(0);
        }
        let raw: Vec<PhprMsgArg> = args
            .iter()
            .map(|a| {
                let mut r = PhprMsgArg { kind: 0, d: 0.0, i: 0, s: std::ptr::null(), slen: 0 };
                match a {
                    MsgArg::Str(s) => {
                        r.s = s.as_ptr();
                        r.slen = s.len() as i32;
                    }
                    MsgArg::Double(d) => (r.kind, r.d) = (1, *d),
                    MsgArg::Int32(i) => (r.kind, r.i) = (2, *i as i64),
                    MsgArg::Int64(i) => (r.kind, r.i) = (3, *i),
                    MsgArg::Date(d) => (r.kind, r.d) = (4, *d),
                }
                r
            })
            .collect();
        let m = self.0;
        // SAFETY: names/args (and their strings) outlive the call.
        fill_u16(|out, cap, st| unsafe {
            phpr_msg_format(m, joined.as_ptr(), joined.len() as i32, raw.as_ptr(), raw.len() as i32, out, cap, st)
        })
        .map(|u| from_u16(&u))
    }
    pub fn parse(&self, text: &[u16]) -> Result<Vec<MsgArg>, UErrorCode> {
        let (mut n, mut st) = (0i32, U_ZERO_ERROR);
        // SAFETY: live formatter; the result array is freed below.
        let p = unsafe { phpr_msg_parse(self.0, text.as_ptr(), text.len() as i32, &mut n, &mut st) };
        if st > 0 || p.is_null() {
            return Err(st.max(U_ILLEGAL_ARGUMENT_ERROR));
        }
        // SAFETY: the shim returned `n` initialised entries.
        let items = unsafe { std::slice::from_raw_parts(p, n.max(0) as usize) };
        let out = items
            .iter()
            .map(|a| match a.kind {
                1 => MsgArg::Double(a.d),
                2 => MsgArg::Int32(a.i as i32),
                3 => MsgArg::Int64(a.i),
                4 => MsgArg::Date(a.d),
                // SAFETY: kind 0 carries a shim-owned UTF-16 buffer of slen.
                _ => MsgArg::Str(unsafe { std::slice::from_raw_parts(a.s, a.slen.max(0) as usize) }.to_vec()),
            })
            .collect();
        // SAFETY: freed exactly once, by the shim that allocated it.
        unsafe { phpr_msg_parse_free(p, n) };
        Ok(out)
    }
    pub fn set_tz(&mut self, id: &[u16]) {
        // SAFETY: live formatter, valid slice.
        unsafe { phpr_msg_set_tz(self.0, id.as_ptr(), id.len() as i32) }
    }
}

impl Drop for MsgFmt {
    fn drop(&mut self) {
        // SAFETY: owned pointer from the shim, deleted exactly once.
        unsafe { phpr_msg_close(self.0) }
    }
}

// ----------------------------- break iterators -----------------------------

/// How a break iterator is built: an ICU UBreakIteratorType for a locale, or
/// rule source / compiled binary rules.
pub enum BrkSpec<'a> {
    Builtin(i32, &'a [u8]),
    Rules(&'a [u16]),
    Binary(&'a [u8]),
}

/// An owned `UBreakIterator*`.
pub struct Brk(*mut c_void);

impl Brk {
    /// `Err((status, line, offset))` (line/offset only for rule source).
    pub fn open(spec: BrkSpec) -> Result<Brk, (UErrorCode, i32, i32)> {
        let mut st = U_ZERO_ERROR;
        let mut pe = UParseError::new();
        // SAFETY: inputs valid for the call; ICU copies what it keeps.
        let p = unsafe {
            match spec {
                BrkSpec::Builtin(ty, loc) => {
                    let l = cstr(loc);
                    sys::ubrk_open(ty, l.as_ptr(), std::ptr::null(), 0, &mut st)
                }
                BrkSpec::Rules(r) => sys::ubrk_openRules(r.as_ptr(), r.len() as i32, std::ptr::null(), 0, &mut pe, &mut st),
                BrkSpec::Binary(b) => sys::ubrk_openBinaryRules(b.as_ptr(), b.len() as i32, std::ptr::null(), 0, &mut st),
            }
        };
        if st > 0 || p.is_null() {
            if !p.is_null() {
                // SAFETY: from ubrk_open*.
                unsafe { sys::ubrk_close(p) };
            }
            return Err((st.max(U_ILLEGAL_ARGUMENT_ERROR), pe.line, pe.offset));
        }
        Ok(Brk(p))
    }
    /// Every boundary of `text` (UTF-8 byte offsets, as ext/intl's UText)
    /// with its rule status vector.
    pub fn boundaries(&mut self, text: &[u8]) -> Result<Vec<(i32, Vec<i32>)>, UErrorCode> {
        let mut st = U_ZERO_ERROR;
        let mut out = Vec::new();
        // SAFETY: the UText borrows `text` only until it is closed below,
        // after the iterator has been run to the end.
        unsafe {
            let ut = sys::utext_openUTF8(std::ptr::null_mut(), text.as_ptr() as *const c_char, text.len() as i64, &mut st);
            if st > 0 {
                return Err(st);
            }
            sys::ubrk_setUText(self.0, ut, &mut st);
            if st <= 0 {
                let mut pos = sys::ubrk_first(self.0);
                while pos >= 0 {
                    let mut v = [0i32; 16];
                    let mut s2 = U_ZERO_ERROR;
                    let n = sys::ubrk_getRuleStatusVec(self.0, v.as_mut_ptr(), 16, &mut s2);
                    out.push((pos, v[..(n.clamp(0, 16)) as usize].to_vec()));
                    pos = sys::ubrk_next(self.0);
                }
                // Detach before the UText (and `text`) go away.
                let mut s3 = U_ZERO_ERROR;
                let empty = sys::utext_openUTF8(std::ptr::null_mut(), c"".as_ptr(), 0, &mut s3);
                sys::ubrk_setUText(self.0, empty, &mut s3);
                sys::utext_close(empty);
            }
            sys::utext_close(ut);
        }
        if st > 0 { Err(st) } else { Ok(out) }
    }
    pub fn rules(&self) -> Result<Vec<u8>, UErrorCode> {
        let p = self.0;
        // SAFETY: live iterator, sized buffer.
        fill_u16(|out, cap, st| unsafe { phpr_brk_rules(p, out, cap, st) }).map(|u| from_u16(&u))
    }
    pub fn binary_rules(&self) -> Result<Vec<u8>, UErrorCode> {
        let mut st = U_ZERO_ERROR;
        // SAFETY: preflight then fill a buffer of the reported size.
        unsafe {
            let n = sys::ubrk_getBinaryRules(self.0, std::ptr::null_mut(), 0, &mut st);
            if st > 0 && st != U_BUFFER_OVERFLOW_ERROR {
                return Err(st);
            }
            let mut buf = vec![0u8; n.max(0) as usize];
            st = U_ZERO_ERROR;
            sys::ubrk_getBinaryRules(self.0, buf.as_mut_ptr(), n, &mut st);
            if st > 0 { Err(st) } else { Ok(buf) }
        }
    }
    pub fn locale(&self, ty: i32) -> Result<Vec<u8>, UErrorCode> {
        let mut st = U_ZERO_ERROR;
        // SAFETY: live iterator; the name is owned by it.
        let p = unsafe { sys::ubrk_getLocaleByType(self.0, ty, &mut st) };
        if st > 0 { Err(st) } else { Ok(static_cstr(p)) }
    }
}

impl Drop for Brk {
    fn drop(&mut self) {
        // SAFETY: owned pointer from ubrk_open*, closed exactly once.
        unsafe { sys::ubrk_close(self.0) }
    }
}

// ------------------------------ IntlTimeZone ------------------------------

/// ICU's default zone (from TZ / the system), as IntlTimeZone::createDefault.
pub fn tz_default() -> Result<Vec<u8>, UErrorCode> {
    // SAFETY: sized buffer.
    fill_u16(|out, cap, st| unsafe { sys::ucal_getDefaultTimeZone(out, cap, st) }).map(|u| from_u16(&u))
}

/// `[rawOffset, dstSavings, useDaylightTime, raw, dst, getOffset failed]`
/// at `date` plus the zone's own ID.
pub fn tz_info(id: &[u16], date: f64, local: bool) -> Result<([i32; 6], Vec<u8>), UErrorCode> {
    let mut info = [0i32; 6];
    // SAFETY: valid slices; the shim writes 6 ints and a sized ID buffer.
    let r = fill_u16(|out, cap, st| unsafe { phpr_tz_info(id.as_ptr(), id.len() as i32, date, local as i32, info.as_mut_ptr(), out, cap, st) })?;
    Ok((info, from_u16(&r)))
}
pub fn tz_display(id: &[u16], daylight: bool, style: i32, locale: &[u8]) -> Result<Vec<u8>, UErrorCode> {
    let l = cstr(locale);
    // SAFETY: valid inputs, sized buffer.
    fill_u16(|out, cap, st| unsafe { phpr_tz_display(id.as_ptr(), id.len() as i32, daylight as i32, style, l.as_ptr(), out, cap, st) })
        .map(|u| from_u16(&u))
}
pub fn tz_same(a: &[u16], b: &[u16]) -> bool {
    // SAFETY: valid slices.
    unsafe { phpr_tz_same(a.as_ptr(), a.len() as i32, b.as_ptr(), b.len() as i32) != 0 }
}
/// The static string lookups (ops of `phpr_tz_str`) → (string, flag).
pub fn tz_str(op: i32, id: &[u16], n: i32, region: &[u8]) -> Result<(Vec<u8>, i32, UErrorCode), UErrorCode> {
    let r = cstr(region);
    let mut flag = 0i32;
    let mut buf = vec![0u16; 256];
    let mut st = U_ZERO_ERROR;
    // SAFETY: valid inputs; 256 UChars hold any zone ID / version.
    let n = unsafe {
        phpr_tz_str(op, id.as_ptr(), id.len() as i32, n, if region.is_empty() { std::ptr::null() } else { r.as_ptr() }, &mut flag, buf.as_mut_ptr(), 256, &mut st)
    };
    if st > 0 {
        return Err(st);
    }
    buf.truncate(n.clamp(0, 256) as usize);
    Ok((from_u16(&buf), flag, st))
}
/// Zone ID enumerations (kinds of `phpr_tz_enum`).
pub fn tz_enum(kind: i32, region: Option<&[u8]>, offset: i32, ty: i32, has_offset: bool) -> Result<Vec<Vec<u8>>, UErrorCode> {
    let r = region.map(cstr);
    let rp = r.as_ref().map_or(std::ptr::null(), |c| c.as_ptr());
    let mut cap = 16384usize;
    loop {
        let mut buf = vec![0u16; cap];
        let mut st = U_ZERO_ERROR;
        // SAFETY: sized buffer; a negative result asks for more room.
        let n = unsafe { phpr_tz_enum(kind, rp, offset, ty, has_offset as i32, buf.as_mut_ptr(), cap as i32, &mut st) };
        if st > 0 {
            return Err(st);
        }
        if n < 0 {
            cap = (-n) as usize;
            continue;
        }
        buf.truncate(n as usize);
        return Ok(buf.split(|&u| u == 0).filter(|s| !s.is_empty()).map(from_u16).collect());
    }
}

// ------------------------------ IntlCalendar ------------------------------

/// An owned `UCalendar*`. Every call takes `&mut self` (ICU recomputes
/// fields lazily, mutating the calendar even in getters).
pub struct Cal(*mut c_void);

fn st_ok<T>(v: T, st: UErrorCode) -> Result<T, UErrorCode> {
    if st > 0 { Err(st) } else { Ok(v) }
}

impl Cal {
    /// `ucal_open(zone, locale, UCAL_DEFAULT)` (the locale's calendar type).
    pub fn open(tz: &[u16], locale: &[u8]) -> Result<Cal, UErrorCode> {
        let l = cstr(locale);
        let mut st = U_ZERO_ERROR;
        // SAFETY: valid inputs; ICU copies them.
        let c = unsafe { sys::ucal_open(tz.as_ptr(), tz.len() as i32, l.as_ptr(), 0, &mut st) };
        if st > 0 || c.is_null() {
            return Err(st.max(U_ILLEGAL_ARGUMENT_ERROR));
        }
        Ok(Cal(c))
    }
    pub fn try_clone(&self) -> Result<Cal, UErrorCode> {
        let mut st = U_ZERO_ERROR;
        // SAFETY: live calendar.
        let c = unsafe { sys::ucal_clone(self.0, &mut st) };
        if st > 0 || c.is_null() { Err(st.max(U_ILLEGAL_ARGUMENT_ERROR)) } else { Ok(Cal(c)) }
    }
    pub fn ptr(&self) -> *const c_void {
        self.0
    }
    /// Field operations: 0 get, 1 set, 2 add, 3 roll, 4 clear (field < 0:
    /// all), 5 isSet, 6..=11 the limits (MINIMUM..ACTUAL_MAXIMUM),
    /// 12 fieldDifference to millis `ms`.
    pub fn field(&mut self, op: i32, f: i32, v: i32, ms: f64) -> Result<i64, UErrorCode> {
        let mut st = U_ZERO_ERROR;
        // SAFETY: live calendar; fields are range-checked by the caller.
        let r = unsafe {
            match op {
                0 => sys::ucal_get(self.0, f, &mut st) as i64,
                1 => {
                    sys::ucal_set(self.0, f, v);
                    1
                }
                2 => {
                    sys::ucal_add(self.0, f, v, &mut st);
                    1
                }
                3 => {
                    sys::ucal_roll(self.0, f, v, &mut st);
                    1
                }
                4 => {
                    if f < 0 {
                        sys::ucal_clear(self.0);
                    } else {
                        sys::ucal_clearField(self.0, f);
                    }
                    1
                }
                5 => sys::ucal_isSet(self.0, f) as i64,
                6..=11 => sys::ucal_getLimit(self.0, f, op - 6, &mut st) as i64,
                _ => sys::ucal_getFieldDifference(self.0, ms, f, &mut st) as i64,
            }
        };
        st_ok(r, st)
    }
    pub fn millis(&mut self) -> Result<f64, UErrorCode> {
        let mut st = U_ZERO_ERROR;
        // SAFETY: live calendar.
        let v = unsafe { sys::ucal_getMillis(self.0, &mut st) };
        st_ok(v, st)
    }
    pub fn set_millis(&mut self, ms: f64) -> Result<(), UErrorCode> {
        let mut st = U_ZERO_ERROR;
        // SAFETY: live calendar.
        unsafe { sys::ucal_setMillis(self.0, ms, &mut st) };
        st_ok((), st)
    }
    pub fn attr(&self, a: i32) -> i32 {
        // SAFETY: live calendar.
        unsafe { sys::ucal_getAttribute(self.0, a) }
    }
    pub fn set_attr(&mut self, a: i32, v: i32) {
        // SAFETY: live calendar.
        unsafe { sys::ucal_setAttribute(self.0, a, v) }
    }
    /// 0 inDaylightTime, 1 isWeekend(ms), 2 dayOfWeekType(v), 3
    /// weekendTransition(v), 4 isLeapYear(v).
    pub fn query(&mut self, op: i32, v: i32, ms: f64) -> Result<i64, UErrorCode> {
        let mut st = U_ZERO_ERROR;
        // SAFETY: live calendar.
        let r = unsafe {
            match op {
                0 => sys::ucal_inDaylightTime(self.0, &mut st) as i64,
                1 => sys::ucal_isWeekend(self.0, ms, &mut st) as i64,
                2 => sys::ucal_getDayOfWeekType(self.0, v, &mut st) as i64,
                3 => sys::ucal_getWeekendTransition(self.0, v, &mut st) as i64,
                _ => phpr_cal_is_leap(self.0, v) as i64,
            }
        };
        st_ok(r, st)
    }
    pub fn equivalent(&self, other: *const c_void) -> bool {
        // SAFETY: both live calendars.
        unsafe { sys::ucal_equivalentTo(self.0, other) }
    }
    pub fn cal_type(&self) -> Vec<u8> {
        let mut st = U_ZERO_ERROR;
        // SAFETY: static keyword string.
        static_cstr(unsafe { sys::ucal_getType(self.0, &mut st) })
    }
    pub fn locale(&self, ty: i32) -> Result<Vec<u8>, UErrorCode> {
        let mut st = U_ZERO_ERROR;
        // SAFETY: owned by the calendar.
        let p = unsafe { sys::ucal_getLocaleByType(self.0, ty, &mut st) };
        st_ok(static_cstr(p), st)
    }
    pub fn tz_id(&self) -> Result<Vec<u8>, UErrorCode> {
        let c = self.0;
        // SAFETY: live calendar, sized buffer.
        fill_u16(|out, cap, st| unsafe { sys::ucal_getTimeZoneID(c, out, cap, st) }).map(|u| from_u16(&u))
    }
    pub fn set_tz(&mut self, id: &[u16]) -> Result<(), UErrorCode> {
        let mut st = U_ZERO_ERROR;
        // SAFETY: live calendar; ICU copies the ID.
        unsafe { sys::ucal_setTimeZone(self.0, id.as_ptr(), id.len() as i32, &mut st) };
        st_ok((), st)
    }
    pub fn gregorian_change(&self) -> Result<f64, UErrorCode> {
        let mut st = U_ZERO_ERROR;
        // SAFETY: live calendar.
        let v = unsafe { sys::ucal_getGregorianChange(self.0, &mut st) };
        st_ok(v, st)
    }
    pub fn set_gregorian_change(&mut self, ms: f64) -> Result<(), UErrorCode> {
        let mut st = U_ZERO_ERROR;
        // SAFETY: live calendar.
        unsafe { sys::ucal_setGregorianChange(self.0, ms, &mut st) };
        st_ok((), st)
    }
}

impl Drop for Cal {
    fn drop(&mut self) {
        // SAFETY: owned pointer from ucal_open/clone, closed exactly once.
        unsafe { sys::ucal_close(self.0) }
    }
}

pub fn cal_now() -> f64 {
    // SAFETY: no arguments.
    unsafe { sys::ucal_getNow() }
}

/// `ucal_getAvailable` locales.
pub fn cal_available() -> Vec<Vec<u8>> {
    // SAFETY: indices below ucal_countAvailable; static strings.
    unsafe { (0..sys::ucal_countAvailable()).map(|i| static_cstr(sys::ucal_getAvailable(i))).collect() }
}

/// `ucal_getKeywordValuesForLocale`.
pub fn cal_keyword_values(key: &[u8], locale: &[u8], common: bool) -> Result<Vec<Vec<u8>>, UErrorCode> {
    let (k, l) = (cstr(key), cstr(locale));
    let mut st = U_ZERO_ERROR;
    // SAFETY: enumeration owned and closed here.
    unsafe {
        let e = sys::ucal_getKeywordValuesForLocale(k.as_ptr(), l.as_ptr(), common, &mut st);
        if st > 0 || e.is_null() {
            return Err(st.max(U_ILLEGAL_ARGUMENT_ERROR));
        }
        let mut out = Vec::new();
        loop {
            let mut n = 0;
            let p = sys::uenum_next(e, &mut n, &mut st);
            if p.is_null() || st > 0 {
                break;
            }
            out.push(static_cstr(p));
        }
        sys::uenum_close(e);
        st_ok(out, st)
    }
}

/// A `UResourceBundle` (ResourceBundle and its nested tables/arrays).
pub struct Res(*mut c_void);

/// A leaf value as `resourcebundle_extract_value` reads it.
pub enum ResVal {
    Str(Vec<u8>),
    Bin(Vec<u8>),
    Int(i32),
    Ints(Vec<i32>),
    /// URES_TABLE / URES_ARRAY: the bundle itself becomes a ResourceBundle.
    Nested,
    Unknown,
}

fn res_wrap(p: *mut c_void, st: UErrorCode) -> Result<Res, UErrorCode> {
    // A failed lookup may still hand back an allocated fill-in: own it so it closes.
    let r = if p.is_null() { None } else { Some(Res(p)) };
    match r {
        Some(r) if st <= 0 => Ok(r),
        _ => Err(st.max(U_MISSING_RESOURCE_ERROR)),
    }
}

impl Res {
    /// `ures_open` / `ures_openDirect` (no fallback); `Ok` carries the
    /// (possibly warning) status.
    pub fn open(path: Option<&[u8]>, locale: &[u8], fallback: bool) -> Result<(Res, UErrorCode), UErrorCode> {
        let p = path.map(cstr);
        let l = cstr(locale);
        let pp = p.as_ref().map_or(std::ptr::null(), |c| c.as_ptr());
        let mut st = U_ZERO_ERROR;
        // SAFETY: valid C strings; the bundle is owned by the result.
        let r = unsafe {
            if fallback { sys::ures_open(pp, l.as_ptr(), &mut st) } else { sys::ures_openDirect(pp, l.as_ptr(), &mut st) }
        };
        res_wrap(r, st).map(|r| (r, st))
    }
    pub fn size(&self) -> i32 {
        // SAFETY: live bundle.
        unsafe { sys::ures_getSize(self.0) }
    }
    /// URES_* type (2 table, 8 array, ...).
    pub fn kind(&self) -> i32 {
        // SAFETY: live bundle.
        unsafe { sys::ures_getType(self.0) }
    }
    pub fn key(&self) -> Vec<u8> {
        // SAFETY: live bundle; key owned by it.
        static_cstr(unsafe { sys::ures_getKey(self.0) })
    }
    pub fn actual_locale(&self) -> Option<Vec<u8>> {
        let mut st = U_ZERO_ERROR;
        // SAFETY: live bundle.
        let p = unsafe { sys::ures_getLocaleByType(self.0, 0, &mut st) };
        if st > 0 { None } else { Some(static_cstr(p)) }
    }
    /// `ures_getByIndex`; `Ok` carries the (possibly warning) status.
    pub fn by_index(&self, i: i32) -> Result<(Res, UErrorCode), UErrorCode> {
        let mut st = U_ZERO_ERROR;
        // SAFETY: live bundle; NULL fill-in allocates a new one.
        let r = unsafe { sys::ures_getByIndex(self.0, i, std::ptr::null_mut(), &mut st) };
        res_wrap(r, st).map(|r| (r, st))
    }
    /// `ures_getByKey` (it falls back along the parent chain of a bundle
    /// opened with fallback, reporting a warning status, like ext/intl).
    pub fn by_key(&self, key: &[u8]) -> Result<(Res, UErrorCode), UErrorCode> {
        let k = cstr(key);
        let mut st = U_ZERO_ERROR;
        // SAFETY: live bundle; NULL fill-in allocates a new one.
        let r = unsafe {
            sys::ures_getByKey(self.0, k.as_ptr(), std::ptr::null_mut(), &mut st)
        };
        res_wrap(r, st).map(|r| (r, st))
    }
    /// The value, read with the caller's incoming status like ext/intl
    /// (a failing status makes ICU's getters fail without looking).
    pub fn value(&self, st_in: UErrorCode) -> Result<ResVal, UErrorCode> {
        let mut st = st_in;
        let mut n = 0i32;
        // SAFETY: live bundle; returned buffers are owned by ICU's data and copied.
        unsafe {
            let v = match self.kind() {
                0 | 6 => {
                    let p = sys::ures_getString(self.0, &mut n, &mut st);
                    if st > 0 || p.is_null() { return Err(st.max(U_ILLEGAL_ARGUMENT_ERROR)) }
                    ResVal::Str(from_u16(std::slice::from_raw_parts(p, n as usize)))
                }
                1 => {
                    let p = sys::ures_getBinary(self.0, &mut n, &mut st);
                    if st > 0 { return Err(st) }
                    ResVal::Bin(if p.is_null() { Vec::new() } else { std::slice::from_raw_parts(p, n as usize).to_vec() })
                }
                7 => {
                    let v = sys::ures_getInt(self.0, &mut st);
                    if st > 0 { return Err(st) }
                    ResVal::Int(v)
                }
                14 => {
                    let p = sys::ures_getIntVector(self.0, &mut n, &mut st);
                    if st > 0 { return Err(st) }
                    ResVal::Ints(if p.is_null() { Vec::new() } else { std::slice::from_raw_parts(p, n as usize).to_vec() })
                }
                2 | 8 => ResVal::Nested,
                _ => ResVal::Unknown,
            };
            Ok(v)
        }
    }
}

impl Drop for Res {
    fn drop(&mut self) {
        // SAFETY: owned bundle, closed exactly once.
        unsafe { sys::ures_close(self.0) }
    }
}

/// `ures_openAvailableLocales(bundle)` drained with `uenum_next`.
pub fn res_locales(path: Option<&[u8]>) -> Result<Vec<Vec<u8>>, UErrorCode> {
    let p = path.map(cstr);
    let pp = p.as_ref().map_or(std::ptr::null(), |c| c.as_ptr());
    let mut st = U_ZERO_ERROR;
    // SAFETY: enumeration owned and closed here.
    unsafe {
        let e = sys::ures_openAvailableLocales(pp, &mut st);
        if st > 0 || e.is_null() {
            return Err(st.max(U_MISSING_RESOURCE_ERROR));
        }
        let mut out = Vec::new();
        loop {
            let mut n = 0;
            let s = sys::uenum_next(e, &mut n, &mut st);
            if s.is_null() || st > 0 {
                break;
            }
            out.push(static_cstr(s));
        }
        sys::uenum_close(e);
        st_ok(out, st)
    }
}

/// `uloc_addLikelySubtags` (`add`) / `uloc_minimizeSubtags`.
pub fn locale_likely(locale: &[u8], add: bool) -> Result<Vec<u8>, UErrorCode> {
    let l = cstr(locale);
    let mut out = vec![0u8; 157];
    let mut st = U_ZERO_ERROR;
    // SAFETY: sized buffer (ULOC_FULLNAME_CAPACITY), valid C string.
    let n = unsafe {
        let o = out.as_mut_ptr() as *mut c_char;
        if add { sys::uloc_addLikelySubtags(l.as_ptr(), o, 156, &mut st) } else { sys::uloc_minimizeSubtags(l.as_ptr(), o, 156, &mut st) }
    };
    if st > 0 || n < 0 {
        return Err(st.max(U_ILLEGAL_ARGUMENT_ERROR));
    }
    out.truncate((n as usize).min(156));
    Ok(out)
}

/// A `UListFormatter` (IntlListFormatter).
pub struct ListFmt(*mut c_void);

impl ListFmt {
    pub fn open(locale: &[u8], ty: i32, width: i32) -> Result<ListFmt, UErrorCode> {
        let l = cstr(locale);
        let mut st = U_ZERO_ERROR;
        // SAFETY: valid C string; the formatter is owned by the result.
        let f = unsafe { sys::ulistfmt_openForType(l.as_ptr(), ty, width, &mut st) };
        if st > 0 || f.is_null() { Err(st.max(U_ILLEGAL_ARGUMENT_ERROR)) } else { Ok(ListFmt(f)) }
    }
    pub fn format(&self, items: &[Vec<u16>]) -> Result<Vec<u8>, UErrorCode> {
        let ptrs: Vec<*const u16> = items.iter().map(|i| i.as_ptr()).collect();
        let lens: Vec<i32> = items.iter().map(|i| i.len() as i32).collect();
        let f = self.0;
        // SAFETY: live formatter; the item buffers outlive the call.
        fill_u16(|out, cap, st| unsafe { sys::ulistfmt_format(f, ptrs.as_ptr(), lens.as_ptr(), items.len() as i32, out, cap, st) })
            .map(|u| from_u16(&u))
    }
}

impl Drop for ListFmt {
    fn drop(&mut self) {
        // SAFETY: owned, closed once.
        unsafe { sys::ulistfmt_close(self.0) }
    }
}

/// A `UDateTimePatternGenerator` (IntlDatePatternGenerator).
pub struct PatGen(*mut c_void);

impl PatGen {
    pub fn open(locale: &[u8]) -> Result<PatGen, UErrorCode> {
        let l = cstr(locale);
        let mut st = U_ZERO_ERROR;
        // SAFETY: valid C string; owned by the result.
        let g = unsafe { sys::udatpg_open(l.as_ptr(), &mut st) };
        if st > 0 || g.is_null() { Err(st.max(U_ILLEGAL_ARGUMENT_ERROR)) } else { Ok(PatGen(g)) }
    }
    pub fn try_clone(&self) -> Result<PatGen, UErrorCode> {
        let mut st = U_ZERO_ERROR;
        // SAFETY: live generator.
        let g = unsafe { sys::udatpg_clone(self.0, &mut st) };
        if st > 0 || g.is_null() { Err(st.max(U_ILLEGAL_ARGUMENT_ERROR)) } else { Ok(PatGen(g)) }
    }
    pub fn best(&mut self, skeleton: &[u16]) -> Result<Vec<u8>, UErrorCode> {
        let g = self.0;
        // SAFETY: live generator, sized buffer.
        fill_u16(|out, cap, st| unsafe { sys::udatpg_getBestPattern(g, skeleton.as_ptr(), skeleton.len() as i32, out, cap, st) })
            .map(|u| from_u16(&u))
    }
}

impl Drop for PatGen {
    fn drop(&mut self) {
        // SAFETY: owned, closed once.
        unsafe { sys::udatpg_close(self.0) }
    }
}

mod cnv;
mod graph;
mod loc;
pub use graph::{gr_count, gr_levenshtein, gr_strpos, gr_substr, GrErr};
mod uni;
mod case;
pub use case::{case_ignorable, cased, simple_lower, title_case};
pub use loc::locale_keywords;
pub use uni::{idna, norm_is_normalized, norm_normalize, norm_raw_decomposition, IdnaOut};
use uni::IdnaInfo;
use cnv::{FromUCb, ToUCb};
pub use cnv::{ucnv_aliases, ucnv_available, ucnv_convert, ucnv_standards, CnvStop, Ucnv};
