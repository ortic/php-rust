//! Normalizer (`unorm2_*`) and IDNA UTS #46 (`uidna_*`), as ext/intl uses them.

use super::*;

/// ICU's `UIDNAInfo`.
#[repr(C)]
pub(super) struct IdnaInfo {
    size: i16,
    is_transitional_different: u8,
    reserved_b3: u8,
    errors: u32,
    reserved_i2: i32,
    reserved_i3: i32,
}

/// The normalizer for a Normalizer::FORM_* value (`None`: no such form).
fn instance(form: i64) -> Option<*const c_void> {
    let mut st = U_ZERO_ERROR;
    // SAFETY: ICU's singletons, never freed.
    let n = unsafe {
        match form {
            4 => sys::unorm2_getNFDInstance(&mut st),
            8 => sys::unorm2_getNFKDInstance(&mut st),
            16 => sys::unorm2_getNFCInstance(&mut st),
            32 => sys::unorm2_getNFKCInstance(&mut st),
            48 => sys::unorm2_getNFKCCasefoldInstance(&mut st),
            _ => return None,
        }
    };
    (st <= 0 && !n.is_null()).then_some(n)
}

/// `unorm2_normalize` of UTF-8 text (`U_INVALID_CHAR_FOUND` for bad UTF-8).
pub fn norm_normalize(text: &[u8], form: i64) -> Result<Vec<u8>, UErrorCode> {
    let u = to_u16(text)?;
    let n = instance(form).ok_or(U_ILLEGAL_ARGUMENT_ERROR)?;
    // SAFETY: singleton normalizer, sized buffer.
    fill_u16(|out, cap, st| unsafe { sys::unorm2_normalize(n, u.as_ptr(), u.len() as i32, out, cap, st) }).map(|o| from_u16(&o))
}

pub fn norm_is_normalized(text: &[u8], form: i64) -> Result<bool, UErrorCode> {
    let u = to_u16(text)?;
    let n = instance(form).ok_or(U_ILLEGAL_ARGUMENT_ERROR)?;
    let mut st = U_ZERO_ERROR;
    // SAFETY: singleton normalizer, valid slice.
    let r = unsafe { sys::unorm2_isNormalized(n, u.as_ptr(), u.len() as i32, &mut st) };
    st_ok(r, st)
}

/// `unorm2_getRawDecomposition` (an unknown form decomposes to "", as ext/intl
/// passes ICU a NULL normalizer and a failing status).
pub fn norm_raw_decomposition(cp: i32, form: i64) -> Option<Vec<u8>> {
    let Some(n) = instance(form) else { return Some(Vec::new()) };
    let mut buf = [0u16; 32];
    let mut st = U_ZERO_ERROR;
    // SAFETY: 32-unit buffer as ext/intl.
    let len = unsafe { sys::unorm2_getRawDecomposition(n, cp, buf.as_mut_ptr(), 32, &mut st) };
    if len < 0 {
        return None;
    }
    Some(from_u16(&buf[..(len as usize).min(32)]))
}

/// What `idn_to_ascii` / `idn_to_utf8` read back.
pub struct IdnaOut {
    pub result: Vec<u8>,
    pub transitional_different: bool,
    pub errors: u32,
}

/// php_intl_idn_to_46: `uidna_openUTS46(options)` then nameToASCII (255-byte
/// buffer) or nameToUnicode (1008); `Ok(None)` when the result does not fit.
pub fn idna(domain: &[u8], options: u32, to_ascii: bool) -> Result<Option<IdnaOut>, UErrorCode> {
    let mut st = U_ZERO_ERROR;
    // SAFETY: the UIDNA is closed below; buffers are sized as ext/intl's.
    unsafe {
        let u = sys::uidna_openUTS46(options, &mut st);
        if st > 0 || u.is_null() {
            return Err(st.max(U_ILLEGAL_ARGUMENT_ERROR));
        }
        let cap: i32 = if to_ascii { 255 } else { 252 * 4 };
        let mut buf = vec![0u8; cap as usize + 1];
        let mut info = IdnaInfo { size: 16, is_transitional_different: 0, reserved_b3: 0, errors: 0, reserved_i2: 0, reserved_i3: 0 };
        let (d, dl, o) = (domain.as_ptr() as *const c_char, domain.len() as i32, buf.as_mut_ptr() as *mut c_char);
        let len = if to_ascii {
            sys::uidna_nameToASCII_UTF8(u, d, dl, o, cap, &mut info, &mut st)
        } else {
            sys::uidna_nameToUnicodeUTF8(u, d, dl, o, cap, &mut info, &mut st)
        };
        sys::uidna_close(u);
        if len >= cap {
            return Ok(None);
        }
        if st > 0 {
            return Err(st);
        }
        buf.truncate(len.max(0) as usize);
        Ok(Some(IdnaOut { result: buf, transitional_different: info.is_transitional_different != 0, errors: info.errors }))
    }
}
