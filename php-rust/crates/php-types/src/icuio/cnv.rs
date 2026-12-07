//! UConverter over `ucnv_*` (split from icuio.rs, line cap).

use super::*;

// -------------------------------- UConverter --------------------------------

pub(super) type ToUCb = unsafe extern "C" fn(*const c_void, *mut c_void, *const c_char, i32, i32, *mut UErrorCode);
pub(super) type FromUCb = unsafe extern "C" fn(*const c_void, *mut c_void, *const u16, i32, i32, i32, *mut UErrorCode);

/// What the recording callbacks saw at the last conversion error.
struct CnvRec {
    reason: i32,
    bytes: Vec<u8>,
    units: Vec<u16>,
    cp: i32,
}

thread_local! {
    static CNV_REC: std::cell::RefCell<Option<CnvRec>> = const { std::cell::RefCell::new(None) };
}

/// Records an error event and leaves the error set, so ICU stops (like
/// UCNV_TO_U_CALLBACK_STOP); reset/close/clone events are ignored.
unsafe extern "C" fn rec_to(_: *const c_void, _: *mut c_void, cu: *const c_char, len: i32, reason: i32, _: *mut UErrorCode) {
    if reason > 2 {
        return;
    }
    // SAFETY: ICU passes `len` valid code units (or NULL).
    let bytes = if cu.is_null() || len <= 0 { Vec::new() } else { unsafe { std::slice::from_raw_parts(cu as *const u8, len as usize) }.to_vec() };
    CNV_REC.with(|r| *r.borrow_mut() = Some(CnvRec { reason, bytes, units: Vec::new(), cp: 0 }));
}
unsafe extern "C" fn rec_from(_: *const c_void, _: *mut c_void, cu: *const u16, len: i32, cp: i32, reason: i32, _: *mut UErrorCode) {
    if reason > 2 {
        return;
    }
    // SAFETY: ICU passes `len` valid UTF-16 units (or NULL).
    let units = if cu.is_null() || len <= 0 { Vec::new() } else { unsafe { std::slice::from_raw_parts(cu, len as usize) }.to_vec() };
    CNV_REC.with(|r| *r.borrow_mut() = Some(CnvRec { reason, bytes: Vec::new(), units, cp }));
}

/// A stopped conversion step: the callback arguments ext/intl would pass.
pub struct CnvStop {
    pub reason: i32,
    pub err: UErrorCode,
    /// toU: the offending bytes; fromU: empty.
    pub bytes: Vec<u8>,
    /// fromU: the offending UTF-16 units.
    pub units: Vec<u16>,
    pub cp: i32,
}

/// A `UConverter`.
pub struct Ucnv(*mut c_void);

impl Ucnv {
    /// `ucnv_open` (NULL name = the default converter); `Ok` carries the
    /// (possibly warning) status. `record` installs the stopping callbacks
    /// that let the prelude run a subclass's toUCallback/fromUCallback.
    pub fn open(name: Option<&[u8]>, record: bool) -> Result<(Ucnv, UErrorCode), UErrorCode> {
        let n = name.map(cstr);
        let mut st = U_ZERO_ERROR;
        // SAFETY: valid C string or NULL; owned by the result.
        let c = unsafe { sys::ucnv_open(n.as_ref().map_or(std::ptr::null(), |c| c.as_ptr()), &mut st) };
        if st > 0 || c.is_null() {
            return Err(st.max(U_ILLEGAL_ARGUMENT_ERROR));
        }
        let c = Ucnv(c);
        if record {
            c.set_recorders()?;
        }
        Ok((c, st))
    }
    fn set_recorders(&self) -> Result<(), UErrorCode> {
        let mut st = U_ZERO_ERROR;
        // SAFETY: live converter; static callbacks without context.
        unsafe {
            sys::ucnv_setToUCallBack(self.0, rec_to, std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut(), &mut st);
            sys::ucnv_setFromUCallBack(self.0, rec_from, std::ptr::null(), std::ptr::null_mut(), std::ptr::null_mut(), &mut st);
        }
        st_ok((), st)
    }
    pub fn try_clone(&self) -> Result<Ucnv, UErrorCode> {
        let mut st = U_ZERO_ERROR;
        // SAFETY: live converter; the clone keeps its callbacks.
        let c = unsafe { sys::ucnv_clone(self.0, &mut st) };
        if st > 0 || c.is_null() { Err(st.max(U_ILLEGAL_ARGUMENT_ERROR)) } else { Ok(Ucnv(c)) }
    }
    pub fn name(&self) -> Result<Vec<u8>, UErrorCode> {
        let mut st = U_ZERO_ERROR;
        // SAFETY: live converter; name owned by ICU.
        let p = unsafe { sys::ucnv_getName(self.0, &mut st) };
        st_ok(static_cstr(p), st)
    }
    pub fn kind(&self) -> i32 {
        // SAFETY: live converter.
        unsafe { sys::ucnv_getType(self.0) }
    }
    pub fn subst(&self) -> Result<Vec<u8>, UErrorCode> {
        let mut buf = [0u8; 127];
        let mut len = 127i8;
        let mut st = U_ZERO_ERROR;
        // SAFETY: 127-byte buffer as ext/intl.
        unsafe { sys::ucnv_getSubstChars(self.0, buf.as_mut_ptr() as *mut c_char, &mut len, &mut st) };
        st_ok(buf[..len.max(0) as usize].to_vec(), st)
    }
    pub fn set_subst(&mut self, chars: &[u8]) -> Result<(), UErrorCode> {
        let mut st = U_ZERO_ERROR;
        // SAFETY: ICU copies at most `len` bytes.
        unsafe { sys::ucnv_setSubstChars(self.0, chars.as_ptr() as *const c_char, chars.len() as i8, &mut st) };
        st_ok((), st)
    }
    pub fn reset(&mut self, to_unicode: bool) {
        // SAFETY: live converter.
        unsafe {
            if to_unicode { sys::ucnv_resetToUnicode(self.0) } else { sys::ucnv_resetFromUnicode(self.0) }
        }
    }
    /// One `ucnv_toUnicode` run from `*pos` (flushing): appends to `out`,
    /// advances `pos`, and stops at the first recorded error.
    pub fn to_step(&mut self, src: &[u8], pos: &mut usize, out: &mut Vec<u16>) -> Result<Option<CnvStop>, UErrorCode> {
        CNV_REC.with(|r| *r.borrow_mut() = None);
        let mut buf = vec![0u16; 1024];
        loop {
            let mut st = U_ZERO_ERROR;
            // SAFETY: source/target pointers stay within their slices; ICU advances them.
            unsafe {
                let base = src.as_ptr() as *const c_char;
                let mut sp = base.add(*pos);
                let mut tp = buf.as_mut_ptr();
                sys::ucnv_toUnicode(self.0, &mut tp, buf.as_ptr().add(buf.len()), &mut sp, base.add(src.len()), std::ptr::null_mut(), true, &mut st);
                out.extend_from_slice(&buf[..tp.offset_from(buf.as_ptr()) as usize]);
                *pos = sp.offset_from(base) as usize;
            }
            if st == U_BUFFER_OVERFLOW_ERROR {
                continue;
            }
            if st > 0 {
                return match CNV_REC.with(|r| r.borrow_mut().take()) {
                    Some(r) => Ok(Some(CnvStop { reason: r.reason, err: st, bytes: r.bytes, units: r.units, cp: r.cp })),
                    None => Err(st),
                };
            }
            return Ok(None);
        }
    }
    /// One `ucnv_fromUnicode` run, like [`Ucnv::to_step`].
    pub fn from_step(&mut self, src: &[u16], pos: &mut usize, out: &mut Vec<u8>) -> Result<Option<CnvStop>, UErrorCode> {
        CNV_REC.with(|r| *r.borrow_mut() = None);
        let mut buf = vec![0u8; 4096];
        loop {
            let mut st = U_ZERO_ERROR;
            // SAFETY: as in to_step.
            unsafe {
                let base = src.as_ptr();
                let mut sp = base.add(*pos);
                let mut tp = buf.as_mut_ptr() as *mut c_char;
                let tb = tp;
                sys::ucnv_fromUnicode(self.0, &mut tp, tb.add(buf.len()), &mut sp, base.add(src.len()), std::ptr::null_mut(), true, &mut st);
                out.extend_from_slice(&buf[..tp.offset_from(tb) as usize]);
                *pos = sp.offset_from(base) as usize;
            }
            if st == U_BUFFER_OVERFLOW_ERROR {
                continue;
            }
            if st > 0 {
                return match CNV_REC.with(|r| r.borrow_mut().take()) {
                    Some(r) => Ok(Some(CnvStop { reason: r.reason, err: st, bytes: r.bytes, units: r.units, cp: r.cp })),
                    None => Err(st),
                };
            }
            return Ok(None);
        }
    }
}

impl Drop for Ucnv {
    fn drop(&mut self) {
        // SAFETY: owned, closed once.
        unsafe { sys::ucnv_close(self.0) }
    }
}

/// php_converter_do_convert with ICU's default callbacks: preflighted
/// `ucnv_toUChars` then `ucnv_fromUChars`, statuses threaded like ext/intl.
pub fn ucnv_convert(dest: &mut Ucnv, src: &mut Ucnv, input: &[u8]) -> Result<Vec<u8>, UErrorCode> {
    let mut st = U_ZERO_ERROR;
    // SAFETY: preflight with NULL/0, then sized buffers; both converters live.
    unsafe {
        let n = sys::ucnv_toUChars(src.0, std::ptr::null_mut(), 0, input.as_ptr() as *const c_char, input.len() as i32, &mut st);
        if st > 0 && st != U_BUFFER_OVERFLOW_ERROR {
            return Err(st);
        }
        let mut tmp = vec![0u16; (n + 1) as usize];
        st = U_ZERO_ERROR;
        let n = sys::ucnv_toUChars(src.0, tmp.as_mut_ptr(), n + 1, input.as_ptr() as *const c_char, input.len() as i32, &mut st);
        if st > 0 {
            return Err(st);
        }
        let m = sys::ucnv_fromUChars(dest.0, std::ptr::null_mut(), 0, tmp.as_ptr(), n, &mut st);
        if st > 0 && st != U_BUFFER_OVERFLOW_ERROR {
            return Err(st);
        }
        let mut out = vec![0u8; (m + 1) as usize];
        st = U_ZERO_ERROR;
        let len = sys::ucnv_fromUChars(dest.0, out.as_mut_ptr() as *mut c_char, m + 1, tmp.as_ptr(), n, &mut st);
        if st > 0 {
            return Err(st);
        }
        out.truncate(len.max(0) as usize);
        Ok(out)
    }
}

pub fn ucnv_available() -> Vec<Vec<u8>> {
    // SAFETY: indices below the count; static names.
    unsafe { (0..sys::ucnv_countAvailable()).map(|i| static_cstr(sys::ucnv_getAvailableName(i))).collect() }
}

pub fn ucnv_aliases(name: &[u8]) -> Result<Vec<Vec<u8>>, UErrorCode> {
    let n = cstr(name);
    let mut st = U_ZERO_ERROR;
    // SAFETY: valid C string; alias strings are static.
    unsafe {
        let count = sys::ucnv_countAliases(n.as_ptr(), &mut st);
        if st > 0 {
            return Err(st);
        }
        let mut out = Vec::with_capacity(count as usize);
        for i in 0..count {
            st = U_ZERO_ERROR;
            let a = sys::ucnv_getAlias(n.as_ptr(), i, &mut st);
            if st > 0 {
                return Err(st);
            }
            out.push(static_cstr(a));
        }
        Ok(out)
    }
}

pub fn ucnv_standards() -> Result<Vec<Vec<u8>>, UErrorCode> {
    // SAFETY: indices below the count; static names.
    unsafe {
        let mut out = Vec::new();
        for i in 0..sys::ucnv_countStandards() {
            let mut st = U_ZERO_ERROR;
            let s = sys::ucnv_getStandard(i, &mut st);
            if st > 0 {
                return Err(st);
            }
            out.push(static_cstr(s));
        }
        Ok(out)
    }
}
