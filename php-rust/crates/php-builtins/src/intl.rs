//! ext/intl host helpers over the system ICU (`php_types::icuio`), backing the
//! prelude `NumberFormatter` / `Collator` / `Locale` classes and their
//! procedural twins (lower/prelude/intl.php). The prelude owns PHP semantics
//! (argument checks, messages, the per-object and global error pair); these
//! helpers only drive ICU.
//!
//! Model (pattern `__tidy_*`): every live formatter / collator is an
//! `icuio::{NumFmt, Coll}` in a per-thread table, addressed by an int handle
//! held in the prelude object (freed by its `__destruct` via `__intl_free`;
//! `__clone` duplicates the native object). Handle 0 = open failed. A call's
//! ICU status is readable right after it through `__intl_status()`; parse
//! positions and parsed currency codes ride `__intl_pos()` / `__intl_str()`.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use php_runtime::Ctx;
use php_types::icuio::{self, Brk, BrkSpec, Cal, Coll, ListFmt, PatGen, Res, ResVal, Ucnv, DateFmt, MsgArg, MsgFmt, Spoof, LocPart, NumArg, NumFmt, Trans, UErrorCode};
use php_types::{convert, PhpArray, PhpError, PhpStr, Zval};

enum Native {
    Fmt(NumFmt),
    Coll(Coll),
    Trans(Trans),
    Date(DateFmt),
    Spoof(Spoof),
    Msg(MsgFmt),
    Cal(Cal),
    Res(Res),
    List(ListFmt),
    Dtpg(PatGen),
    Cnv(Ucnv),
}

thread_local! {
    static TABLE: RefCell<HashMap<i64, Native>> = RefCell::new(HashMap::new());
    static NEXT: Cell<i64> = const { Cell::new(1) };
    static STATUS: Cell<UErrorCode> = const { Cell::new(0) };
    static POS: Cell<i64> = const { Cell::new(0) };
    static LAST_STR: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    /// The last ICU parse error (line, offset, pre, post) for `__intl_pe()`.
    static PARSE_ERR: RefCell<icuio::ParseErr> = const { RefCell::new((0, -1, Vec::new(), Vec::new())) };
    /// The global intl error (`intl_get_error_code/message`): code + custom text.
    static ERROR: RefCell<(i64, Vec<u8>)> = const { RefCell::new((0, Vec::new())) };
}

fn arg_bytes(args: &[Zval], ctx: &mut Ctx, i: usize) -> Vec<u8> {
    args.get(i).map(|v| convert::to_zstr(v, ctx.diags).as_bytes().to_vec()).unwrap_or_default()
}
fn arg_long(args: &[Zval], ctx: &mut Ctx, i: usize) -> i64 {
    args.get(i).map(|v| convert::to_long_cast(v, ctx.diags)).unwrap_or(0)
}
fn str_z(b: Vec<u8>) -> Zval {
    Zval::Str(PhpStr::new(b))
}
fn set_status(st: UErrorCode) {
    STATUS.with(|s| s.set(st));
}
/// `Ok(v)` → v with status 0; `Err(st)` → false with status st.
fn ok_or_false(r: Result<Zval, UErrorCode>) -> Zval {
    match r {
        Ok(v) => {
            set_status(0);
            v
        }
        Err(st) => {
            set_status(st);
            Zval::Bool(false)
        }
    }
}
fn insert(n: Native) -> i64 {
    let h = NEXT.with(|c| {
        let h = c.get();
        c.set(h + 1);
        h
    });
    TABLE.with(|t| t.borrow_mut().insert(h, n));
    h
}
fn with_fmt<R>(h: i64, f: impl FnOnce(&mut NumFmt) -> Result<R, UErrorCode>) -> Result<R, UErrorCode> {
    TABLE.with(|t| match t.borrow_mut().get_mut(&h) {
        Some(Native::Fmt(n)) => f(n),
        _ => Err(icuio::U_ILLEGAL_ARGUMENT_ERROR),
    })
}
fn with_coll<R>(h: i64, f: impl FnOnce(&mut Coll) -> Result<R, UErrorCode>) -> Result<R, UErrorCode> {
    TABLE.with(|t| match t.borrow_mut().get_mut(&h) {
        Some(Native::Coll(n)) => f(n),
        _ => Err(icuio::U_ILLEGAL_ARGUMENT_ERROR),
    })
}
fn u16_arg(args: &[Zval], ctx: &mut Ctx, i: usize) -> Result<Vec<u16>, UErrorCode> {
    icuio::to_u16(&arg_bytes(args, ctx, i))
}

// ------------------------------ errors ------------------------------

/// `__intl_err_raw(int $code, string $msg)`: set the global error ("" = none);
/// the prelude's `__intl_err` adds intl.error_level / intl.use_exceptions.
/// A null message sets only the code (intl_error_set_code: IntlChar keeps
/// the previous text).
pub fn intl_err_set(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let code = arg_long(args, ctx, 0);
    if matches!(args.get(1).map(|v| v.deref_clone()), Some(Zval::Null)) {
        ERROR.with(|e| e.borrow_mut().0 = code);
        return Ok(Zval::Null);
    }
    let msg = arg_bytes(args, ctx, 1);
    ERROR.with(|e| *e.borrow_mut() = (code, msg));
    Ok(Zval::Null)
}
/// `__intl_err_get()` → [code, raw message] of the global error.
pub fn intl_err_get(_: &[Zval], _: &mut Ctx) -> Result<Zval, PhpError> {
    let (c, m) = ERROR.with(|e| e.borrow().clone());
    let mut a = PhpArray::new();
    let _ = a.append(Zval::Long(c));
    let _ = a.append(str_z(m));
    Ok(Zval::Array(std::rc::Rc::new(a)))
}
pub fn intl_status(_: &[Zval], _: &mut Ctx) -> Result<Zval, PhpError> {
    Ok(Zval::Long(STATUS.with(|s| s.get()) as i64))
}
/// `__intl_pe()` → [line, offset, pre-context, post-context] of the last
/// ICU parse error (intl_parse_error_to_string's input).
pub fn intl_pe(_: &[Zval], _: &mut Ctx) -> Result<Zval, PhpError> {
    let (l, o, pre, post) = PARSE_ERR.with(|e| e.borrow().clone());
    Ok(list(vec![Zval::Long(l as i64), Zval::Long(o as i64), str_z(pre), str_z(post)]))
}
pub fn intl_pos(_: &[Zval], _: &mut Ctx) -> Result<Zval, PhpError> {
    Ok(Zval::Long(POS.with(|s| s.get())))
}
pub fn intl_str(_: &[Zval], _: &mut Ctx) -> Result<Zval, PhpError> {
    Ok(str_z(LAST_STR.with(|s| s.borrow().clone())))
}
/// `intl_get_error_code(): int`.
pub fn intl_get_error_code(_: &[Zval], _: &mut Ctx) -> Result<Zval, PhpError> {
    Ok(Zval::Long(ERROR.with(|e| e.borrow().0)))
}
/// `intl_get_error_message(): string` — "custom text: U_NAME", or just the
/// name when no text was recorded (intl_errors_get_message).
pub fn intl_get_error_message(_: &[Zval], _: &mut Ctx) -> Result<Zval, PhpError> {
    let (code, msg) = ERROR.with(|e| e.borrow().clone());
    let name = icuio::error_name(code as i32).into_bytes();
    if msg.is_empty() {
        return Ok(str_z(name));
    }
    let mut out = msg;
    out.extend_from_slice(b": ");
    out.extend_from_slice(&name);
    Ok(str_z(out))
}
/// `intl_error_name(int $errorCode): string`.
pub fn intl_error_name(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    Ok(str_z(icuio::error_name(arg_long(args, ctx, 0) as i32).into_bytes()))
}
/// `intl_is_failure(int $errorCode): bool` — `U_FAILURE`.
pub fn intl_is_failure(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    Ok(Zval::Bool(arg_long(args, ctx, 0) > 0))
}
/// `__intl_free($h)`.
pub fn intl_free(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let h = arg_long(args, ctx, 0);
    Ok(Zval::Bool(TABLE.with(|t| t.borrow_mut().remove(&h)).is_some()))
}

// ------------------------------ locales ------------------------------

/// `__intl_locale_default()`: ICU's default locale (the prelude consults the
/// intl.default_locale INI first, like intl_locale_get_default).
pub fn intl_locale_default(_: &[Zval], _: &mut Ctx) -> Result<Zval, PhpError> {
    Ok(str_z(icuio::locale_default()))
}
fn part_of(n: i64) -> LocPart {
    match n {
        1 => LocPart::Language,
        2 => LocPart::Script,
        3 => LocPart::Country,
        4 => LocPart::Variant,
        _ => LocPart::Canonical,
    }
}
/// `__intl_loc_part($locale, $part)`: 0 canonical, 1 language, 2 script,
/// 3 region, 4 variant.
pub fn intl_loc_part(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let l = arg_bytes(args, ctx, 0);
    let p = part_of(arg_long(args, ctx, 1));
    Ok(ok_or_false(icuio::locale_part(&l, p).map(str_z)))
}
/// `__intl_loc_iso3($locale)`: the ISO-639-2 language code, "" if none.
pub fn intl_loc_iso3(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let l = arg_bytes(args, ctx, 0);
    Ok(str_z(icuio::locale_iso3_language(&l)))
}
/// `__intl_loc_keywords($locale)` → [keyword => value], null when ICU opens
/// no keyword enumeration, false (status set) on a value lookup failure.
pub fn intl_loc_keywords(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let l = arg_bytes(args, ctx, 0);
    Ok(ok_or_false(icuio::locale_keywords(&l).map(|kw| match kw {
        None => Zval::Null,
        Some(kw) => {
            let mut a = PhpArray::new();
            for (k, v) in kw {
                a.insert(php_types::Key::from_bytes(&k), str_z(v));
            }
            Zval::Array(std::rc::Rc::new(a))
        }
    })))
}
/// `__intl_loc_disp($locale, $inLocale, $part)` (0 = full display name).
pub fn intl_loc_disp(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let l = arg_bytes(args, ctx, 0);
    let d = arg_bytes(args, ctx, 1);
    let p = part_of(arg_long(args, ctx, 2));
    Ok(ok_or_false(icuio::locale_display(&l, &d, p).map(str_z)))
}

// --------------------------- number formats ---------------------------

/// `__numfmt_open($locale, $style, ?$pattern)` → handle (0 on failure; the
/// status, warnings included, via `__intl_status()`).
pub fn numfmt_open(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let loc = arg_bytes(args, ctx, 0);
    let style = arg_long(args, ctx, 1) as i32;
    let pat = match args.get(2).map(|v| v.deref_clone()) {
        Some(Zval::Null) | None => None,
        Some(_) => match u16_arg(args, ctx, 2) {
            Ok(p) => Some(p),
            Err(st) => {
                set_status(st);
                return Ok(Zval::Long(0));
            }
        },
    };
    Ok(match NumFmt::open(style, pat.as_deref(), &loc) {
        Ok((f, st)) => {
            set_status(st);
            Zval::Long(insert(Native::Fmt(f)))
        }
        Err(st) => {
            set_status(st);
            Zval::Long(0)
        }
    })
}
/// `__intl_clone($h)` → new handle for a duplicate of the native object.
pub fn intl_clone(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let h = arg_long(args, ctx, 0);
    let dup = TABLE.with(|t| match t.borrow().get(&h) {
        Some(Native::Fmt(f)) => f.try_clone().map(Native::Fmt),
        Some(Native::Trans(t)) => t.try_clone().map(Native::Trans),
        Some(Native::Date(d)) => d.try_clone().map(Native::Date),
        Some(Native::Spoof(d)) => d.try_clone().map(Native::Spoof),
        Some(Native::Msg(d)) => d.try_clone().map(Native::Msg),
        Some(Native::Cal(d)) => d.try_clone().map(Native::Cal),
        Some(Native::Dtpg(d)) => d.try_clone().map(Native::Dtpg),
        Some(Native::Cnv(d)) => d.try_clone().map(Native::Cnv),
        // Collator is uncloneable in PHP (the prelude never asks).
        _ => Err(icuio::U_ILLEGAL_ARGUMENT_ERROR),
    });
    Ok(match dup {
        Ok(n) => {
            set_status(0);
            Zval::Long(insert(n))
        }
        Err(st) => {
            set_status(st);
            Zval::Long(0)
        }
    })
}
/// `__numfmt_format($h, $kind, $value)`; kind 1 int32, 2 int64, 3 double.
pub fn numfmt_format(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let h = arg_long(args, ctx, 0);
    let n = match arg_long(args, ctx, 1) {
        1 => NumArg::Int32(arg_long(args, ctx, 2) as i32),
        2 => NumArg::Int64(arg_long(args, ctx, 2)),
        _ => NumArg::Double(args.get(2).map(convert::to_double).unwrap_or(0.0)),
    };
    Ok(ok_or_false(with_fmt(h, |f| f.format(n)).map(str_z)))
}
/// `__numfmt_format_cur($h, $value, $currency)`.
pub fn numfmt_format_cur(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let h = arg_long(args, ctx, 0);
    let v = args.get(1).map(convert::to_double).unwrap_or(0.0);
    let r = u16_arg(args, ctx, 2).and_then(|cur| with_fmt(h, |f| f.format_currency(v, &cur)));
    Ok(ok_or_false(r.map(str_z)))
}
/// `__numfmt_parse($h, $kind, $text, $pos)`; kind 1 int32, 2 int64, else
/// double. The end position is left for `__intl_pos()`.
pub fn numfmt_parse(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let h = arg_long(args, ctx, 0);
    let kind = arg_long(args, ctx, 1);
    let mut pos = arg_long(args, ctx, 3) as i32;
    let r = u16_arg(args, ctx, 2).and_then(|t| with_fmt(h, |f| f.parse(&t, kind, &mut pos)));
    POS.with(|p| p.set(pos as i64));
    Ok(ok_or_false(r.map(|v| match v {
        NumArg::Int32(i) => Zval::Long(i as i64),
        NumArg::Int64(i) => Zval::Long(i),
        NumArg::Double(d) => Zval::Double(d),
    })))
}
/// `__numfmt_parse_cur($h, $text, $pos)` → float|false; currency via `__intl_str()`.
pub fn numfmt_parse_cur(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let h = arg_long(args, ctx, 0);
    let mut pos = arg_long(args, ctx, 2) as i32;
    let r = u16_arg(args, ctx, 1).and_then(|t| with_fmt(h, |f| f.parse_currency(&t, &mut pos)));
    POS.with(|p| p.set(pos as i64));
    Ok(ok_or_false(r.map(|(v, cur)| {
        LAST_STR.with(|s| *s.borrow_mut() = cur);
        Zval::Double(v)
    })))
}
/// `__numfmt_attr($h, $attr, $double)` → int (float when `$double`).
pub fn numfmt_attr(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let h = arg_long(args, ctx, 0);
    let a = arg_long(args, ctx, 1) as i32;
    let dbl = args.get(2).is_some_and(convert::is_true_silent);
    Ok(ok_or_false(with_fmt(h, |f| {
        Ok(if dbl { Zval::Double(f.double_attr(a)) } else { Zval::Long(f.attr(a) as i64) })
    })))
}
/// `__numfmt_set_attr($h, $attr, int|float $v)`.
pub fn numfmt_set_attr(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let h = arg_long(args, ctx, 0);
    let a = arg_long(args, ctx, 1) as i32;
    let v = args.get(2).map(|v| v.deref_clone()).unwrap_or(Zval::Long(0));
    Ok(ok_or_false(with_fmt(h, |f| {
        match v {
            Zval::Double(d) => f.set_double_attr(a, d),
            other => f.set_attr(a, convert::to_long_cast(&other, ctx.diags) as i32),
        }
        Ok(Zval::Bool(true))
    })))
}
/// `__numfmt_text($h, $kind, $tag)`: kind 0 text attribute, 1 symbol, 2 pattern.
pub fn numfmt_text(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let h = arg_long(args, ctx, 0);
    let kind = arg_long(args, ctx, 1);
    let tag = arg_long(args, ctx, 2) as i32;
    Ok(ok_or_false(
        with_fmt(h, |f| match kind {
            0 => f.text_attr(tag),
            1 => f.symbol(tag),
            _ => f.pattern(),
        })
        .map(str_z),
    ))
}
/// `__numfmt_set_text($h, $kind, $tag, $value)`: kinds as `__numfmt_text`.
pub fn numfmt_set_text(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let h = arg_long(args, ctx, 0);
    let kind = arg_long(args, ctx, 1);
    let tag = arg_long(args, ctx, 2) as i32;
    let r = u16_arg(args, ctx, 3).and_then(|v| {
        with_fmt(h, |f| match kind {
            0 => f.set_text_attr(tag, &v),
            1 => f.set_symbol(tag, &v),
            _ => f.set_pattern(&v).map_err(|(st, pe)| {
                PARSE_ERR.with(|e| *e.borrow_mut() = pe);
                st
            }),
        })
    });
    Ok(ok_or_false(r.map(|_| Zval::Bool(true))))
}
/// `__intl_obj_locale($h, $type)` for either native kind.
pub fn intl_obj_locale(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let h = arg_long(args, ctx, 0);
    let ty = arg_long(args, ctx, 1) as i32;
    let r = TABLE.with(|t| match t.borrow().get(&h) {
        Some(Native::Fmt(f)) => f.locale(ty),
        Some(Native::Coll(c)) => c.locale(ty),
        Some(Native::Date(d)) => d.locale(ty),
        _ => Err(icuio::U_ILLEGAL_ARGUMENT_ERROR),
    });
    Ok(ok_or_false(r.map(str_z)))
}

// ------------------------------ collation ------------------------------

/// `__coll_open($locale)` → handle (0 on failure).
pub fn coll_open(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let loc = arg_bytes(args, ctx, 0);
    Ok(match Coll::open(&loc) {
        Ok((c, st)) => {
            set_status(st);
            Zval::Long(insert(Native::Coll(c)))
        }
        Err(st) => {
            set_status(st);
            Zval::Long(0)
        }
    })
}
/// `__coll_cmp($h, $a, $b)` → -1|0|1, false on a UTF-8 conversion failure
/// (status says which: 1 = first argument, 2 = second, via `__intl_pos()`).
pub fn coll_cmp(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let h = arg_long(args, ctx, 0);
    let a = u16_arg(args, ctx, 1);
    let b = u16_arg(args, ctx, 2);
    let (a, b) = match (a, b) {
        (Ok(a), Ok(b)) => (a, b),
        (Err(st), _) | (_, Err(st)) => {
            POS.with(|p| p.set(if args.get(1).is_some() && icuio::to_u16(&arg_bytes(args, ctx, 1)).is_err() { 1 } else { 2 }));
            set_status(st);
            return Ok(Zval::Bool(false));
        }
    };
    Ok(ok_or_false(with_coll(h, |c| Ok(Zval::Long(c.compare(&a, &b) as i64)))))
}
/// `__coll_attr($h, $attr)`; attr -1 = strength.
pub fn coll_attr(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let h = arg_long(args, ctx, 0);
    let a = arg_long(args, ctx, 1) as i32;
    Ok(ok_or_false(with_coll(h, |c| if a < 0 { Ok(c.strength()) } else { c.attr(a) }).map(|v| Zval::Long(v as i64))))
}
/// `__coll_set_attr($h, $attr, $value)`; attr -1 = strength.
pub fn coll_set_attr(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let h = arg_long(args, ctx, 0);
    let a = arg_long(args, ctx, 1) as i32;
    let v = arg_long(args, ctx, 2) as i32;
    let r = with_coll(h, |c| {
        if a < 0 {
            c.set_strength(v);
            Ok(())
        } else {
            c.set_attr(a, v)
        }
    });
    Ok(ok_or_false(r.map(|_| Zval::Bool(true))))
}
/// `__coll_sortkey($h, $s)` → binary sort key | false.
pub fn coll_sortkey(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let h = arg_long(args, ctx, 0);
    let r = u16_arg(args, ctx, 1).and_then(|s| with_coll(h, |c| Ok(c.sort_key(&s))));
    Ok(ok_or_false(r.map(str_z)))
}

// ------------------------------ locales (2) ------------------------------

/// `__intl_loc_rtl($locale)` — `uloc_isRightToLeft`.
pub fn intl_loc_rtl(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let l = arg_bytes(args, ctx, 0);
    Ok(Zval::Bool(icuio::locale_is_rtl(&l)))
}
/// `__intl_accept($header)` → locale | false (nothing acceptable / failure;
/// the status tells which).
pub fn intl_accept(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let h = arg_bytes(args, ctx, 0);
    Ok(ok_or_false(icuio::accept_language(&h).map(|r| r.map_or(Zval::Bool(false), str_z))))
}

// ---------------------------- transliterators ----------------------------

fn handle_or_zero(r: Result<Native, UErrorCode>) -> Zval {
    match r {
        Ok(n) => {
            set_status(0);
            Zval::Long(insert(n))
        }
        Err(st) => {
            set_status(st);
            Zval::Long(0)
        }
    }
}
fn with_trans<R>(h: i64, f: impl FnOnce(&Trans) -> Result<R, UErrorCode>) -> Result<R, UErrorCode> {
    TABLE.with(|t| match t.borrow().get(&h) {
        Some(Native::Trans(n)) => f(n),
        _ => Err(icuio::U_ILLEGAL_ARGUMENT_ERROR),
    })
}
/// `__trans_open($id, $direction)` → handle (0 on failure).
pub fn trans_open(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let dir = arg_long(args, ctx, 1) as i32;
    Ok(handle_or_zero(u16_arg(args, ctx, 0).and_then(|id| Trans::open(&id, dir)).map(Native::Trans)))
}
/// `__trans_rules($rules, $direction)` → handle; on a parse failure 0, with
/// the error offset in `__intl_pos()` and "pre\0post" context in `__intl_str()`.
pub fn trans_rules(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let dir = arg_long(args, ctx, 1) as i32;
    let rules = match u16_arg(args, ctx, 0) {
        Ok(r) => r,
        Err(st) => {
            POS.with(|p| p.set(-1));
            set_status(st);
            return Ok(Zval::Long(0));
        }
    };
    Ok(match Trans::from_rules(&rules, dir) {
        Ok(t) => handle_or_zero(Ok(Native::Trans(t))),
        Err((st, off, pre, post)) => {
            PARSE_ERR.with(|e| *e.borrow_mut() = (0, off, pre.clone(), post.clone()));
            POS.with(|p| p.set(off as i64));
            LAST_STR.with(|s| {
                let mut b = pre;
                b.push(0);
                b.extend_from_slice(&post);
                *s.borrow_mut() = b;
            });
            set_status(st);
            Zval::Long(0)
        }
    })
}
/// `__trans_inverse($h)` → handle of the inverse (0 on failure).
pub fn trans_inverse(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let h = arg_long(args, ctx, 0);
    Ok(handle_or_zero(with_trans(h, |t| t.inverse()).map(Native::Trans)))
}
/// `__trans_id($h)` → the ICU ID.
pub fn trans_id(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let h = arg_long(args, ctx, 0);
    Ok(ok_or_false(with_trans(h, |t| Ok(str_z(t.id())))))
}
/// `__trans_run($h, $text, $start, $end)` → string | false. Status
/// `U_INVALID_CHAR_FOUND` = bad UTF-8; `U_ILLEGAL_ARGUMENT_ERROR` = range
/// past the UTF-16 length (reported in `__intl_pos()`).
pub fn trans_run(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let h = arg_long(args, ctx, 0);
    let start = arg_long(args, ctx, 2);
    let end = arg_long(args, ctx, 3);
    let text = match u16_arg(args, ctx, 1) {
        Ok(t) => t,
        Err(st) => return Ok(ok_or_false(Err(st))),
    };
    let len = text.len() as i64;
    if start > len || end > len {
        POS.with(|p| p.set(len));
        return Ok(ok_or_false(Err(icuio::U_ILLEGAL_ARGUMENT_ERROR)));
    }
    let limit = if end == -1 { len } else { end };
    Ok(ok_or_false(with_trans(h, |t| t.transliterate(&text, start as i32, limit as i32)).map(str_z)))
}
/// `__trans_ids()` → list of every transliterator ID | false.
pub fn trans_ids(_: &[Zval], _: &mut Ctx) -> Result<Zval, PhpError> {
    Ok(ok_or_false(icuio::transliterator_ids().map(|ids| {
        let mut a = PhpArray::new();
        for id in ids {
            let _ = a.append(str_z(id));
        }
        Zval::Array(std::rc::Rc::new(a))
    })))
}

// ----------------------------- date formats -----------------------------

fn with_date<R>(h: i64, f: impl FnOnce(&mut DateFmt) -> Result<R, UErrorCode>) -> Result<R, UErrorCode> {
    TABLE.with(|t| match t.borrow_mut().get_mut(&h) {
        Some(Native::Date(n)) => f(n),
        _ => Err(icuio::U_ILLEGAL_ARGUMENT_ERROR),
    })
}
/// `__datefmt_tz_ok($id)` — whether ICU knows the zone.
pub fn datefmt_tz_ok(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    Ok(Zval::Bool(u16_arg(args, ctx, 0).is_ok_and(|id| icuio::tz_known(&id))))
}
/// `__datefmt_open($locale, $date, $time, $tz, $pattern, $gregorian)` → handle | 0.
pub fn datefmt_open(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let loc = arg_bytes(args, ctx, 0);
    let (d, t) = (arg_long(args, ctx, 1) as i32, arg_long(args, ctx, 2) as i32);
    let greg = args.get(5).is_some_and(convert::is_true_silent);
    let r = u16_arg(args, ctx, 3).and_then(|tz| {
        let pat = match args.get(4).map(|v| v.deref_clone()) {
            Some(Zval::Null) | None => None,
            Some(_) => Some(u16_arg(args, ctx, 4)?),
        };
        DateFmt::open(d, t, &loc, &tz, pat.as_deref(), greg)
    });
    Ok(handle_or_zero(r.map(Native::Date)))
}
/// `__datefmt_format($h, $millis)` → string | false.
pub fn datefmt_format(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let h = arg_long(args, ctx, 0);
    let ms = args.get(1).map(convert::to_double).unwrap_or(0.0);
    Ok(ok_or_false(with_date(h, |f| f.format(ms)).map(str_z)))
}
/// `__datefmt_wall($tz, $y, $mon0, $mday, $h, $m, $s)` → millis | false.
pub fn datefmt_wall(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let mut f = [0i32; 6];
    for (i, v) in f.iter_mut().enumerate() {
        *v = arg_long(args, ctx, i + 1) as i32;
    }
    Ok(ok_or_false(u16_arg(args, ctx, 0).and_then(|tz| icuio::wall_millis(&tz, f)).map(Zval::Double)))
}
/// `__datefmt_parse($h, $text, $pos)` → millis (float) | false; end in `__intl_pos()`.
pub fn datefmt_parse(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let h = arg_long(args, ctx, 0);
    let mut pos = arg_long(args, ctx, 2) as i32;
    let r = u16_arg(args, ctx, 1).and_then(|t| with_date(h, |f| f.parse(&t, &mut pos)));
    POS.with(|p| p.set(pos as i64));
    Ok(ok_or_false(r.map(Zval::Double)))
}
/// `__datefmt_get($h, $what)`: 0 pattern, 1 lenient, 2 time zone ID.
pub fn datefmt_get(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let h = arg_long(args, ctx, 0);
    let what = arg_long(args, ctx, 1);
    Ok(ok_or_false(with_date(h, |f| match what {
        0 => f.pattern().map(str_z),
        1 => Ok(Zval::Bool(f.lenient())),
        _ => f.tz_id().map(str_z),
    })))
}
/// `__datefmt_set($h, $what, $value[, $locale])`: 0 pattern, 1 lenient,
/// 2 time zone, 3 calendar (value = gregorian?, arg 3 the locale, arg 4 the tz).
pub fn datefmt_set(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let h = arg_long(args, ctx, 0);
    let what = arg_long(args, ctx, 1);
    let r = match what {
        0 => u16_arg(args, ctx, 2).and_then(|p| with_date(h, |f| Ok(f.set_pattern(&p)))),
        1 => {
            let v = args.get(2).is_some_and(convert::is_true_silent);
            with_date(h, |f| Ok(f.set_lenient(v)))
        }
        2 => u16_arg(args, ctx, 2).and_then(|tz| with_date(h, |f| f.set_tz(&tz))),
        _ => {
            let greg = args.get(2).is_some_and(convert::is_true_silent);
            let loc = arg_bytes(args, ctx, 3);
            u16_arg(args, ctx, 4).and_then(|tz| with_date(h, |f| f.set_calendar(&loc, &tz, greg)))
        }
    };
    Ok(ok_or_false(r.map(|_| Zval::Bool(true))))
}

// -------------------------------- IntlChar --------------------------------

fn uchar_zval(o: icuio::UcharOut) -> Zval {
    use icuio::UcharOut::*;
    match o {
        Bool(b) => Zval::Bool(b),
        Int(i) => Zval::Long(i),
        Cp(c) => Zval::Long(c as i64),
        Str(s) => str_z(s),
        Float(f) => Zval::Double(f),
        Version(v) => {
            let mut a = PhpArray::new();
            for x in v {
                let _ = a.append(Zval::Long(x as i64));
            }
            Zval::Array(std::rc::Rc::new(a))
        }
        Fail => Zval::Bool(false),
    }
}
/// `__ichar_cp($fn, int|string $codepoint)` → int | null, setting the global
/// error on failure (convert_cp: one UTF-8 code point, or 0..=0x10FFFF).
pub fn ichar_cp(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let func = arg_bytes(args, ctx, 0);
    let fail = |text: &str| {
        let mut m = func.clone();
        m.extend_from_slice(b"(): ");
        m.extend_from_slice(text.as_bytes());
        ERROR.with(|e| *e.borrow_mut() = (icuio::U_ILLEGAL_ARGUMENT_ERROR as i64, m));
        Ok(Zval::Null)
    };
    let cp: i64 = match args.get(1).map(|v| v.deref_clone()) {
        Some(Zval::Str(s)) => {
            let b = s.as_bytes();
            let (cp, used) = match std::str::from_utf8(b) {
                Ok(t) => match t.chars().next() {
                    Some(c) => (c as i64, c.len_utf8()),
                    None => (-1, 0),
                },
                Err(e) if e.valid_up_to() > 0 => {
                    let c = std::str::from_utf8(&b[..e.valid_up_to()]).unwrap().chars().next().unwrap();
                    (c as i64, c.len_utf8())
                }
                Err(e) => (-1, e.error_len().unwrap_or(b.len())),
            };
            if b.is_empty() || used != b.len() {
                return fail("Passing a UTF-8 character for codepoint requires a string which is exactly one UTF-8 codepoint long.");
            }
            cp
        }
        Some(v) => convert::to_long_cast(&v, ctx.diags),
        None => -1,
    };
    if !(0..=0x10FFFF).contains(&cp) {
        return fail("Codepoint out of range");
    }
    Ok(Zval::Long(cp))
}
/// `__ichar($op, $cp, $arg)` — see icuio::uchar_op.
pub fn ichar(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let op = arg_long(args, ctx, 0);
    let c = arg_long(args, ctx, 1) as i32;
    let a = arg_long(args, ctx, 2);
    Ok(uchar_zval(icuio::uchar_op(op, c, a)))
}
/// `__ichar_chr($cp)`: UTF-8 bytes of a code point (U8_APPEND: surrogates
/// encode as 3 bytes like any BMP value).
pub fn ichar_chr(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let c = arg_long(args, ctx, 0) as u32;
    let b = match c {
        0..=0x7F => vec![c as u8],
        0x80..=0x7FF => vec![0xC0 | (c >> 6) as u8, 0x80 | (c & 0x3F) as u8],
        0x800..=0xFFFF => vec![0xE0 | (c >> 12) as u8, 0x80 | ((c >> 6) & 0x3F) as u8, 0x80 | (c & 0x3F) as u8],
        _ => vec![
            0xF0 | (c >> 18) as u8,
            0x80 | ((c >> 12) & 0x3F) as u8,
            0x80 | ((c >> 6) & 0x3F) as u8,
            0x80 | (c & 0x3F) as u8,
        ],
    };
    Ok(str_z(b))
}
/// `__ichar_prop($op, $a, $b, $c, $name)` — see icuio::uchar_prop.
pub fn ichar_prop(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let op = arg_long(args, ctx, 0);
    let (a, b, c) = (arg_long(args, ctx, 1) as i32, arg_long(args, ctx, 2) as i32, arg_long(args, ctx, 3) as i32);
    let name = arg_bytes(args, ctx, 4);
    Ok(icuio::uchar_prop(op, a, b, c, &name).map_or(Zval::Bool(false), uchar_zval))
}
/// `__ichar_from_name($name, $choice)` → int | null; sets only the code
/// (INTL_CHECK_STATUS_OR_NULL with a NULL message), zero on success.
pub fn ichar_from_name(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let name = arg_bytes(args, ctx, 0);
    let choice = arg_long(args, ctx, 1) as i32;
    Ok(match icuio::char_from_name(&name, choice) {
        Ok(c) => {
            ERROR.with(|e| e.borrow_mut().0 = 0);
            Zval::Long(c as i64)
        }
        Err(st) => {
            ERROR.with(|e| e.borrow_mut().0 = st as i64);
            Zval::Null
        }
    })
}
/// `__ichar_version()` → [major, minor, micro, milli] of ICU's Unicode.
pub fn ichar_version(_: &[Zval], _: &mut Ctx) -> Result<Zval, PhpError> {
    Ok(uchar_zval(icuio::UcharOut::Version(icuio::unicode_version())))
}
/// `__ichar_types()` → list of [start, limit, type] ranges.
pub fn ichar_types(_: &[Zval], _: &mut Ctx) -> Result<Zval, PhpError> {
    let mut a = PhpArray::new();
    for (s, l, t) in icuio::char_type_ranges() {
        let mut r = PhpArray::new();
        for x in [s, l, t] {
            let _ = r.append(Zval::Long(x as i64));
        }
        let _ = a.append(Zval::Array(std::rc::Rc::new(r)));
    }
    Ok(Zval::Array(std::rc::Rc::new(a)))
}

// ------------------------------ Spoofchecker ------------------------------

/// `__spoof($op, $h, $a, $b)`: 0 open → handle; 1 check($a) → bits; 2
/// confusable($a, $b) → bits; 3 setChecks($a); 4 setAllowedLocales($a);
/// 5 setRestrictionLevel($a); 6 setAllowedChars($a, $b options). Failures
/// are false with the status in `__intl_status()`.
pub fn spoof(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let op = arg_long(args, ctx, 0);
    if op == 0 {
        return Ok(handle_or_zero(Spoof::open().map(Native::Spoof)));
    }
    let h = arg_long(args, ctx, 1);
    let r: Result<Zval, UErrorCode> = match op {
        1 => {
            let t = arg_bytes(args, ctx, 2);
            with_spoof(h, |s| s.check(&t)).map(|v| Zval::Long(v as i64))
        }
        2 => {
            let (a, b) = (arg_bytes(args, ctx, 2), arg_bytes(args, ctx, 3));
            with_spoof(h, |s| s.confusable(&a, &b)).map(|v| Zval::Long(v as i64))
        }
        3 => {
            let v = arg_long(args, ctx, 2) as i32;
            with_spoof(h, |s| s.set_checks(v)).map(|_| Zval::Bool(true))
        }
        4 => {
            let l = arg_bytes(args, ctx, 2);
            with_spoof(h, |s| s.set_locales(&l)).map(|_| Zval::Bool(true))
        }
        5 => {
            let v = arg_long(args, ctx, 2) as i32;
            with_spoof(h, |s| Ok(s.set_level(v))).map(|_| Zval::Bool(true))
        }
        _ => {
            let o = arg_long(args, ctx, 3) as u32;
            u16_arg(args, ctx, 2).and_then(|p| with_spoof(h, |s| s.set_chars(&p, o))).map(|_| Zval::Bool(true))
        }
    };
    Ok(ok_or_false(r))
}
fn with_spoof<R>(h: i64, f: impl FnOnce(&mut Spoof) -> Result<R, UErrorCode>) -> Result<R, UErrorCode> {
    TABLE.with(|t| match t.borrow_mut().get_mut(&h) {
        Some(Native::Spoof(n)) => f(n),
        _ => Err(icuio::U_ILLEGAL_ARGUMENT_ERROR),
    })
}

// ---------------------------- MessageFormatter ----------------------------

fn with_msg<R>(h: i64, f: impl FnOnce(&mut MsgFmt) -> Result<R, UErrorCode>) -> Result<R, UErrorCode> {
    TABLE.with(|t| match t.borrow_mut().get_mut(&h) {
        Some(Native::Msg(n)) => f(n),
        _ => Err(icuio::U_ILLEGAL_ARGUMENT_ERROR),
    })
}
fn list(items: Vec<Zval>) -> Zval {
    let mut a = PhpArray::new();
    for v in items {
        let _ = a.append(v);
    }
    Zval::Array(std::rc::Rc::new(a))
}
/// `__msgfmt($op, $h, $a, $b)`: 0 open($a pattern, $b locale) → handle | 0;
/// 1 arg kinds → list of [name, kind]; 2 format($a names, $b list of
/// [kind, value]) → string | false; 3 parse($a) → list | false (dates as
/// float seconds); 4 applyPattern($a) → true | [line, offset] | false;
/// 5 locale; 6 set the date subformats' zone to $a.
pub fn msgfmt(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let op = arg_long(args, ctx, 0);
    let h = arg_long(args, ctx, 1);
    match op {
        0 => {
            let loc = arg_bytes(args, ctx, 3);
            let r = u16_arg(args, ctx, 2).map_err(|st| (st, (0, -1, Vec::new(), Vec::new()))).and_then(|p| MsgFmt::open(&p, &loc));
            Ok(match r {
                Ok((m, st)) => {
                    set_status(st);
                    Zval::Long(insert(Native::Msg(m)))
                }
                Err((st, pe)) => {
                    PARSE_ERR.with(|e| *e.borrow_mut() = pe);
                    set_status(st);
                    Zval::Long(0)
                }
            })
        }
        1 => Ok(ok_or_false(with_msg(h, |m| m.arg_kinds()).map(|v| {
            list(v.into_iter().map(|(n, k)| list(vec![str_z(n), Zval::Long(k as i64)])).collect())
        }))),
        2 => {
            let (mut names, mut vals) = (Vec::new(), Vec::new());
            if let Some(Zval::Array(a)) = args.get(2).map(|v| v.deref_clone()) {
                for (_, v) in a.iter() {
                    names.push(icuio::to_u16(convert::to_zstr(v, ctx.diags).as_bytes()).unwrap_or_default());
                }
            }
            if let Some(Zval::Array(a)) = args.get(3).map(|v| v.deref_clone()) {
                for (_, pair) in a.iter() {
                    let Zval::Array(p) = pair.deref_clone() else { continue };
                    let mut it = p.iter().map(|(_, v)| v.deref_clone());
                    let kind = it.next().map(|k| convert::to_long_cast(&k, ctx.diags)).unwrap_or(0);
                    let v = it.next().unwrap_or(Zval::Null);
                    vals.push(match kind {
                        0 => MsgArg::Str(icuio::to_u16(convert::to_zstr(&v, ctx.diags).as_bytes()).unwrap_or_default()),
                        1 => MsgArg::Double(convert::to_double(&v)),
                        2 => MsgArg::Int32(convert::to_long_cast(&v, ctx.diags) as i32),
                        3 => MsgArg::Int64(convert::to_long_cast(&v, ctx.diags)),
                        _ => MsgArg::Date(convert::to_double(&v)),
                    });
                }
            }
            Ok(ok_or_false(with_msg(h, |m| m.format(&names, &vals)).map(str_z)))
        }
        3 => {
            let r = u16_arg(args, ctx, 2).and_then(|t| with_msg(h, |m| m.parse(&t)));
            Ok(ok_or_false(r.map(|v| {
                list(v.into_iter()
                    .map(|a| match a {
                        MsgArg::Str(s) => str_z(icuio::from_u16(&s)),
                        MsgArg::Double(d) => Zval::Double(d),
                        MsgArg::Int32(i) => Zval::Long(i as i64),
                        MsgArg::Int64(i) => Zval::Long(i),
                        MsgArg::Date(d) => Zval::Double(d / 1000.0),
                    })
                    .collect())
            })))
        }
        4 => {
            let p = match u16_arg(args, ctx, 2) {
                Ok(p) => p,
                Err(st) => return Ok(ok_or_false(Err(st))),
            };
            Ok(match with_msg(h, |m| Ok(m.apply(&p))) {
                Ok(Ok(())) => ok_or_false(Ok(Zval::Bool(true))),
                Ok(Err((st, line, off))) => {
                    set_status(st);
                    list(vec![Zval::Long(line as i64), Zval::Long(off as i64)])
                }
                Err(st) => ok_or_false(Err(st)),
            })
        }
        5 => Ok(ok_or_false(with_msg(h, |m| Ok(str_z(m.locale()))))),
        _ => {
            let r = u16_arg(args, ctx, 2).and_then(|id| with_msg(h, |m| Ok(m.set_tz(&id))));
            Ok(ok_or_false(r.map(|_| Zval::Bool(true))))
        }
    }
}

// ----------------------------- break iterators -----------------------------

/// UTF-8 code point starts as ext/intl's CodePointBreakIterator walks its
/// UText: each ill-formed sequence (maximal subpart) is one U+FFFD.
fn code_points(b: &[u8]) -> (Vec<i64>, Vec<i64>) {
    let (mut pos, mut cps) = (vec![0i64], Vec::new());
    let mut i = 0;
    while i < b.len() {
        let (cp, len) = match std::str::from_utf8(&b[i..]) {
            Ok(t) => t.chars().next().map(|c| (c as i64, c.len_utf8())).unwrap_or((0xFFFD, 1)),
            Err(e) if e.valid_up_to() > 0 => {
                let c = std::str::from_utf8(&b[i..i + e.valid_up_to()]).unwrap_or("").chars().next().unwrap_or('\u{FFFD}');
                (c as i64, c.len_utf8())
            }
            Err(e) => (0xFFFD, e.error_len().unwrap_or(b.len() - i)),
        };
        i += len;
        pos.push(i as i64);
        cps.push(cp);
    }
    (pos, cps)
}
fn spec_open(args: &[Zval], ctx: &mut Ctx) -> Result<Brk, (UErrorCode, i32, i32)> {
    let kind = arg_long(args, ctx, 1) as i32;
    let src = arg_bytes(args, ctx, 2);
    match kind {
        9 => {
            let r = icuio::to_u16(&src).map_err(|st| (st, -1, -1))?;
            Brk::open(BrkSpec::Rules(&r))
        }
        10 => Brk::open(BrkSpec::Binary(&src)),
        _ => Brk::open(BrkSpec::Builtin(kind, &src)),
    }
}
/// `__brk($op, $kind, $src, $a)`: kind is a UBreakIteratorType (0..4) with
/// $src the locale, 9 rule source, 10 binary rules, 5 code points.
/// op 0 validate → true | false (status; parse line in `__intl_str()`,
/// offset in `__intl_pos()`); 1 boundaries of text $a → [positions,
/// status vectors | code points]; 2 rules; 3 binary rules; 4 locale ($a type).
pub fn brk(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let op = arg_long(args, ctx, 0);
    if op == 1 && arg_long(args, ctx, 1) == 5 {
        let (pos, cps) = code_points(&arg_bytes(args, ctx, 3));
        return Ok(list(vec![
            list(pos.into_iter().map(Zval::Long).collect()),
            list(cps.into_iter().map(Zval::Long).collect()),
        ]));
    }
    let mut b = match spec_open(args, ctx) {
        Ok(b) => b,
        Err((st, line, off)) => {
            POS.with(|p| p.set(off as i64));
            LAST_STR.with(|s| *s.borrow_mut() = line.to_string().into_bytes());
            return Ok(ok_or_false(Err(st)));
        }
    };
    Ok(ok_or_false(match op {
        0 => Ok(Zval::Bool(true)),
        1 => {
            let text = arg_bytes(args, ctx, 3);
            b.boundaries(&text).map(|v| {
                let (mut pos, mut sts) = (Vec::new(), Vec::new());
                for (p, s) in v {
                    pos.push(Zval::Long(p as i64));
                    sts.push(list(s.into_iter().map(|x| Zval::Long(x as i64)).collect()));
                }
                list(vec![list(pos), list(sts)])
            })
        }
        2 => b.rules().map(str_z),
        3 => b.binary_rules().map(str_z),
        _ => {
            let ty = arg_long(args, ctx, 3) as i32;
            b.locale(ty).map(str_z)
        }
    }))
}

// ------------------------------ IntlTimeZone ------------------------------

/// `__tz($op, $id, $a, $b, $c)`: 0 info($a date ms, $b local) → [id, raw,
/// dstSavings, useDaylight, rawAt, dstAt, failed]; 1 display($a daylight,
/// $b style, $c locale); 2 hasSameRules($a other id); 3 string lookup
/// ($a op, $b n, $c region) → [string, flag, status] | false; 4 enumeration
/// ($id kind, $a region|null, $b offset|null, $c type) → list | false;
/// 5 ICU's default zone ID.
/// ID conversion failures are false with U_INVALID_CHAR_FOUND.
pub fn tz(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let op = arg_long(args, ctx, 0);
    if op == 5 {
        return Ok(ok_or_false(icuio::tz_default().map(str_z)));
    }
    if op == 4 {
        let kind = arg_long(args, ctx, 1) as i32;
        let region = match args.get(2).map(|v| v.deref_clone()) {
            Some(Zval::Null) | None => None,
            Some(_) => Some(arg_bytes(args, ctx, 2)),
        };
        let off = match args.get(3).map(|v| v.deref_clone()) {
            Some(Zval::Null) | None => None,
            Some(v) => Some(convert::to_long_cast(&v, ctx.diags) as i32),
        };
        let ty = arg_long(args, ctx, 4) as i32;
        let r = icuio::tz_enum(kind, region.as_deref(), off.unwrap_or(0), ty, off.is_some());
        return Ok(ok_or_false(r.map(|v| list(v.into_iter().map(str_z).collect()))));
    }
    let id = match u16_arg(args, ctx, 1) {
        Ok(id) => id,
        Err(st) => return Ok(ok_or_false(Err(st))),
    };
    let r = match op {
        0 => {
            let date = args.get(2).map(convert::to_double).unwrap_or(0.0);
            let local = args.get(3).is_some_and(convert::is_true_silent);
            icuio::tz_info(&id, date, local).map(|(i, name)| {
                let mut v = vec![str_z(name)];
                v.extend(i.iter().map(|&x| Zval::Long(x as i64)));
                list(v)
            })
        }
        1 => {
            let dl = args.get(2).is_some_and(convert::is_true_silent);
            let style = arg_long(args, ctx, 3) as i32;
            let loc = arg_bytes(args, ctx, 4);
            icuio::tz_display(&id, dl, style, &loc).map(str_z)
        }
        2 => u16_arg(args, ctx, 2).map(|o| Zval::Bool(icuio::tz_same(&id, &o))),
        _ => {
            let sub = arg_long(args, ctx, 2) as i32;
            let n = arg_long(args, ctx, 3) as i32;
            let region = match args.get(4).map(|v| v.deref_clone()) {
                Some(Zval::Null) | None => Vec::new(),
                Some(_) => arg_bytes(args, ctx, 4),
            };
            icuio::tz_str(sub, &id, n, &region)
                .map(|(s, f, st)| list(vec![str_z(s), Zval::Long(f as i64), Zval::Long(st as i64)]))
        }
    };
    Ok(ok_or_false(r))
}

// ------------------------------ IntlCalendar ------------------------------

fn with_cal<R>(h: i64, f: impl FnOnce(&mut Cal) -> Result<R, UErrorCode>) -> Result<R, UErrorCode> {
    TABLE.with(|t| match t.borrow_mut().get_mut(&h) {
        Some(Native::Cal(n)) => f(n),
        _ => Err(icuio::U_ILLEGAL_ARGUMENT_ERROR),
    })
}
/// `__cal($op, $h, $a, $b, $c, $d)`: 0 open($a zone, $b locale) → handle
/// | 0; 1 field($a op, $b field, $c value, $d millis) → int (see
/// Cal::field); 2 getMillis; 3 setMillis($a); 4 attribute($a); 5 set
/// attribute($a, $b); 6 query($a op, $b value, $c millis); 7
/// equivalentTo($a other handle); 8 type; 9 locale($a type); 10 zone ID;
/// 11 setTimeZone($a); 12/13 get/set Gregorian change; 14 now; 15
/// available locales; 16 keyword values($a key, $b locale, $c common).
/// ICU failures: false with the status in `__intl_status()`.
pub fn cal(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let op = arg_long(args, ctx, 0);
    let h = arg_long(args, ctx, 1);
    let int = |i: usize, ctx: &mut Ctx| arg_long(args, ctx, i + 2) as i32;
    let dbl = |i: usize| args.get(i + 2).map(convert::to_double).unwrap_or(0.0);
    let r: Result<Zval, UErrorCode> = match op {
        0 => {
            let loc = arg_bytes(args, ctx, 3);
            return Ok(handle_or_zero(u16_arg(args, ctx, 2).and_then(|tz| Cal::open(&tz, &loc)).map(Native::Cal)));
        }
        1 => {
            let (o, f, v, ms) = (int(0, ctx), int(1, ctx), int(2, ctx), dbl(3));
            with_cal(h, |c| c.field(o, f, v, ms)).map(Zval::Long)
        }
        2 => with_cal(h, |c| c.millis()).map(Zval::Double),
        3 => {
            let ms = dbl(0);
            with_cal(h, |c| c.set_millis(ms)).map(|_| Zval::Bool(true))
        }
        4 => {
            let a = int(0, ctx);
            with_cal(h, |c| Ok(Zval::Long(c.attr(a) as i64)))
        }
        5 => {
            let (a, v) = (int(0, ctx), int(1, ctx));
            with_cal(h, |c| Ok(c.set_attr(a, v))).map(|_| Zval::Bool(true))
        }
        6 => {
            let (o, v, ms) = (int(0, ctx), int(1, ctx), dbl(2));
            with_cal(h, |c| c.query(o, v, ms)).map(Zval::Long)
        }
        7 => {
            let other = arg_long(args, ctx, 2);
            TABLE.with(|t| {
                let t = t.borrow();
                match (t.get(&h), t.get(&other)) {
                    (Some(Native::Cal(a)), Some(Native::Cal(b))) => Ok(Zval::Bool(a.equivalent(b.ptr()))),
                    _ => Err(icuio::U_ILLEGAL_ARGUMENT_ERROR),
                }
            })
        }
        8 => with_cal(h, |c| Ok(str_z(c.cal_type()))),
        9 => {
            let ty = int(0, ctx);
            with_cal(h, |c| c.locale(ty)).map(str_z)
        }
        10 => with_cal(h, |c| c.tz_id()).map(str_z),
        11 => u16_arg(args, ctx, 2).and_then(|id| with_cal(h, |c| c.set_tz(&id))).map(|_| Zval::Bool(true)),
        12 => with_cal(h, |c| c.gregorian_change()).map(Zval::Double),
        13 => {
            let ms = dbl(0);
            with_cal(h, |c| c.set_gregorian_change(ms)).map(|_| Zval::Bool(true))
        }
        14 => Ok(Zval::Double(icuio::cal_now())),
        15 => Ok(list(icuio::cal_available().into_iter().map(str_z).collect())),
        _ => {
            let (k, l) = (arg_bytes(args, ctx, 2), arg_bytes(args, ctx, 3));
            let common = args.get(4).is_some_and(convert::is_true_silent);
            icuio::cal_keyword_values(&k, &l, common).map(|v| list(v.into_iter().map(str_z).collect()))
        }
    };
    Ok(ok_or_false(r))
}

/// `__datefmt_cal($op, $h, $a, $b)`: 0 clone of the formatter's calendar →
/// handle | 0; 1 adopt calendar handle $a; 2 parse text $a from position $b
/// into the formatter's calendar → its millis; 3 the same → localtime array.
pub fn datefmt_cal(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let op = arg_long(args, ctx, 0);
    let h = arg_long(args, ctx, 1);
    match op {
        0 => Ok(handle_or_zero(with_date(h, |f| f.calendar()).map(Native::Cal))),
        1 => {
            let c = arg_long(args, ctx, 2);
            let r = TABLE.with(|t| {
                let mut t = t.borrow_mut();
                let cal = match t.get(&c) {
                    Some(Native::Cal(c)) => c.try_clone()?,
                    _ => return Err(icuio::U_ILLEGAL_ARGUMENT_ERROR),
                };
                match t.get_mut(&h) {
                    Some(Native::Date(f)) => {
                        f.adopt_calendar(&cal);
                        Ok(Zval::Bool(true))
                    }
                    _ => Err(icuio::U_ILLEGAL_ARGUMENT_ERROR),
                }
            });
            Ok(ok_or_false(r))
        }
        _ => {
            let mut pos = arg_long(args, ctx, 3) as i32;
            let r = u16_arg(args, ctx, 2).and_then(|t| {
                with_date(h, |f| {
                    f.parse_calendar(&t, &mut pos)?;
                    f.calendar()
                })
            });
            POS.with(|p| p.set(pos as i64));
            let r = r.and_then(|mut c| {
                if op == 2 {
                    return c.millis().map(Zval::Double);
                }
                let mut g = |f: i32| c.field(0, f, 0, 0.0);
                let mut a = PhpArray::new();
                for (k, f, d) in [(&b"tm_sec"[..], 13, 0), (b"tm_min", 12, 0), (b"tm_hour", 11, 0), (b"tm_year", 1, 1900),
                    (b"tm_mday", 5, 0), (b"tm_wday", 7, 1), (b"tm_yday", 6, 0), (b"tm_mon", 2, 0)] {
                    a.insert(php_types::Key::from_bytes(k), Zval::Long(g(f)? - d));
                }
                let dst = c.query(0, 0, 0.0)?;
                a.insert(php_types::Key::from_bytes(b"tm_isdst"), Zval::Long(dst));
                Ok(Zval::Array(std::rc::Rc::new(a)))
            });
            Ok(ok_or_false(r))
        }
    }
}

// ----------------------------- ResourceBundle -----------------------------

fn opt_bytes(args: &[Zval], ctx: &mut Ctx, i: usize) -> Option<Vec<u8>> {
    match args.get(i).map(|v| v.deref_clone()) {
        None | Some(Zval::Null) => None,
        _ => Some(arg_bytes(args, ctx, i)),
    }
}
/// `[status, type, value]`: type 0 a leaf value, 1 a nested bundle handle,
/// 2 an unknown resource type, 3 a failed read (value = the ICU status).
fn res_entry(r: Res, st: UErrorCode, st_in: UErrorCode) -> Zval {
    let (ty, v) = match r.value(st_in) {
        Ok(ResVal::Str(b)) | Ok(ResVal::Bin(b)) => (0, str_z(b)),
        Ok(ResVal::Int(i)) => (0, Zval::Long(i as i64)),
        Ok(ResVal::Ints(v)) => (0, list(v.into_iter().map(|i| Zval::Long(i as i64)).collect())),
        Ok(ResVal::Nested) => (1, Zval::Long(insert(Native::Res(r)))),
        Ok(ResVal::Unknown) => (2, Zval::Null),
        // ext/intl names the getter that failed.
        Err(e) => {
            let what: &[u8] = match r.kind() {
                1 => b"binary",
                7 => b"integer",
                14 => b"vector",
                _ => b"string",
            };
            (3, list(vec![Zval::Long(e as i64), str_z(what.to_vec())]))
        }
    };
    list(vec![Zval::Long(st as i64), Zval::Long(ty), v])
}
/// `__rb($op, $h, ...)`: 0 open($a path|null, $b locale, $c fallback) →
/// [handle, status, actual locale]; 1 size; 2 fetch($a key|index) →
/// res_entry; 3 iterate($a index, $b incoming status) →
/// [key|null, res_entry]; 4 available locales($a path|null); 5 is a
/// table. ICU failures: false with the status in `__intl_status()`.
pub fn rb(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let op = arg_long(args, ctx, 0);
    let h = arg_long(args, ctx, 1);
    let with = |f: &mut dyn FnMut(&Res) -> Result<Zval, UErrorCode>| {
        TABLE.with(|t| match t.borrow().get(&h) {
            Some(Native::Res(r)) => f(r),
            _ => Err(icuio::U_ILLEGAL_ARGUMENT_ERROR),
        })
    };
    // Child lookups return the child out of the table borrow (a nested
    // bundle is inserted into the table afterwards).
    let child = |f: &mut dyn FnMut(&Res) -> Result<(Res, UErrorCode, Zval), UErrorCode>| {
        TABLE.with(|t| match t.borrow().get(&h) {
            Some(Native::Res(r)) => f(r),
            _ => Err(icuio::U_ILLEGAL_ARGUMENT_ERROR),
        })
    };
    let r: Result<Zval, UErrorCode> = match op {
        0 => {
            let path = opt_bytes(args, ctx, 2);
            let loc = arg_bytes(args, ctx, 3);
            let fb = args.get(4).is_some_and(convert::is_true_silent);
            Res::open(path.as_deref(), &loc, fb).map(|(r, st)| {
                let l = r.actual_locale().map(str_z).unwrap_or(Zval::Null);
                list(vec![Zval::Long(insert(Native::Res(r))), Zval::Long(st as i64), l])
            })
        }
        1 => with(&mut |r| Ok(Zval::Long(r.size() as i64))),
        2 => {
            let key = args.get(2).map(|v| v.deref_clone()).unwrap_or(Zval::Null);
            let kb = if let Zval::Long(_) = key { None } else { Some(arg_bytes(args, ctx, 2)) };
            child(&mut |r| {
                let (c, st) = match (&key, &kb) {
                    (Zval::Long(i), _) => r.by_index(*i as i32)?,
                    (_, Some(k)) => r.by_key(k)?,
                    _ => return Err(icuio::U_ILLEGAL_ARGUMENT_ERROR),
                };
                Ok((c, st, Zval::Null))
            })
            .map(|(c, st, _)| res_entry(c, st, st))
        }
        3 => {
            let i = arg_long(args, ctx, 2) as i32;
            let st_in = arg_long(args, ctx, 3) as UErrorCode;
            child(&mut |r| {
                let table = r.kind() == 2;
                let (c, _) = r.by_index(i)?;
                let k = if table { str_z(c.key()) } else { Zval::Null };
                Ok((c, 0, k))
            })
            .map(|(c, _, k)| list(vec![k, res_entry(c, 0, st_in)]))
        }
        4 => {
            let path = opt_bytes(args, ctx, 2);
            icuio::res_locales(path.as_deref()).map(|v| list(v.into_iter().map(str_z).collect()))
        }
        _ => with(&mut |r| Ok(Zval::Bool(r.kind() == 2))),
    };
    Ok(ok_or_false(r))
}

// ------------------ IntlListFormatter / IntlDatePatternGenerator ------------------

/// `__intl_misc($op, $h, $a, $b, $c)`: 0 likely subtags($a locale, $b add?)
/// → string; 1 list formatter open($a locale, $b type, $c width) → handle |
/// 0; 2 list format($a list of strings); 3 pattern generator open($a
/// locale) → handle | 0; 4 best pattern($a skeleton). ICU failures: false
/// with the status in `__intl_status()`.
pub fn intl_misc(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let op = arg_long(args, ctx, 0);
    let h = arg_long(args, ctx, 1);
    let r: Result<Zval, UErrorCode> = match op {
        0 => {
            let l = arg_bytes(args, ctx, 2);
            let add = args.get(3).is_some_and(convert::is_true_silent);
            icuio::locale_likely(&l, add).map(str_z)
        }
        1 => {
            let l = arg_bytes(args, ctx, 2);
            let (t, w) = (arg_long(args, ctx, 3) as i32, arg_long(args, ctx, 4) as i32);
            return Ok(handle_or_zero(ListFmt::open(&l, t, w).map(Native::List)));
        }
        2 => {
            // The prelude has already converted every item to a string.
            let items: Result<Vec<Vec<u16>>, UErrorCode> = match args.get(2).map(|v| v.deref_clone()) {
                Some(Zval::Array(a)) => a
                    .iter()
                    .map(|(_, v)| match v.deref_clone() {
                        Zval::Str(s) => icuio::to_u16(s.as_bytes()),
                        _ => Err(icuio::U_ILLEGAL_ARGUMENT_ERROR),
                    })
                    .collect(),
                _ => Ok(Vec::new()),
            };
            items.and_then(|items| {
                TABLE.with(|t| match t.borrow().get(&h) {
                    Some(Native::List(f)) => f.format(&items).map(str_z),
                    _ => Err(icuio::U_ILLEGAL_ARGUMENT_ERROR),
                })
            })
        }
        3 => {
            let l = arg_bytes(args, ctx, 2);
            return Ok(handle_or_zero(PatGen::open(&l).map(Native::Dtpg)));
        }
        _ => u16_arg(args, ctx, 2).and_then(|sk| {
            TABLE.with(|t| match t.borrow_mut().get_mut(&h) {
                Some(Native::Dtpg(g)) => g.best(&sk).map(str_z),
                _ => Err(icuio::U_ILLEGAL_ARGUMENT_ERROR),
            })
        }),
    };
    Ok(ok_or_false(r))
}

// -------------------------------- UConverter --------------------------------

/// A stepwise conversion (a UConverter subclass's callbacks run in the
/// prelude between steps).
struct CnvSess {
    cnv: i64,
    to: bool,
    src_b: Vec<u8>,
    src_u: Vec<u16>,
    pos: usize,
    out_u: Vec<u16>,
    out_b: Vec<u8>,
}

thread_local! {
    static CNV_SESS: RefCell<HashMap<i64, CnvSess>> = RefCell::new(HashMap::new());
}

fn with_cnv<R>(h: i64, f: impl FnOnce(&mut Ucnv) -> Result<R, UErrorCode>) -> Result<R, UErrorCode> {
    TABLE.with(|t| match t.borrow_mut().get_mut(&h) {
        Some(Native::Cnv(c)) => f(c),
        _ => Err(icuio::U_ILLEGAL_ARGUMENT_ERROR),
    })
}
fn names(v: Vec<Vec<u8>>) -> Zval {
    list(v.into_iter().map(str_z).collect())
}
/// U8_NEXT as ext/intl's toUnicode append uses it: each character becomes
/// ONE UChar (supplementary ones truncated, ill-formed ones U_SENTINEL → 0xFFFF).
fn u8_next_units(b: &[u8], out: &mut Vec<u16>) {
    let mut i = 0;
    while i < b.len() {
        match std::str::from_utf8(&b[i..]) {
            Ok(rest) => {
                out.extend(rest.chars().map(|c| c as u32 as u16));
                return;
            }
            Err(e) => {
                let ok = e.valid_up_to();
                // SAFETY-free: the prefix was just validated.
                out.extend(std::str::from_utf8(&b[i..i + ok]).unwrap_or("").chars().map(|c| c as u32 as u16));
                i += ok;
                out.push(0xFFFF);
                i += e.error_len().unwrap_or(b.len() - i).max(1);
            }
        }
    }
}
/// `__ucnv($op, $h, $a, $b)`: 0 open($a name|null, $b record callbacks) →
/// [handle, status]; 1 name; 2 type; 3 subst chars; 4 set subst chars($a);
/// 5 convert(dest $h, src $a, input $b) with ICU's default callbacks; 6
/// available; 7 aliases($a); 8 standards; 10 begin a session on converter
/// $h ($a 0 toU over string $b | 1 fromU over session $b's output) → id; 11
/// step → [0] done | [1, reason, err, bytes, code points, cp, rest]; 12
/// append($a list of int|string); 13 free; 14 output bytes. ICU failures:
/// false with the status in `__intl_status()`.
pub fn ucnv(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let op = arg_long(args, ctx, 0);
    let h = arg_long(args, ctx, 1);
    let r: Result<Zval, UErrorCode> = match op {
        0 => {
            let name = opt_bytes(args, ctx, 2);
            let rec = args.get(3).is_some_and(convert::is_true_silent);
            Ucnv::open(name.as_deref(), rec).map(|(c, st)| list(vec![Zval::Long(insert(Native::Cnv(c))), Zval::Long(st as i64)]))
        }
        1 => with_cnv(h, |c| c.name()).map(str_z),
        2 => with_cnv(h, |c| Ok(Zval::Long(c.kind() as i64))),
        3 => with_cnv(h, |c| c.subst()).map(str_z),
        4 => {
            let chars = arg_bytes(args, ctx, 2);
            with_cnv(h, |c| c.set_subst(&chars)).map(|_| Zval::Bool(true))
        }
        5 => {
            let (src, input) = (arg_long(args, ctx, 2), arg_bytes(args, ctx, 3));
            TABLE.with(|t| {
                let mut t = t.borrow_mut();
                // Both converters are borrowed at once: take the source out.
                let Some(Native::Cnv(mut s)) = t.remove(&src) else { return Err(icuio::U_ILLEGAL_ARGUMENT_ERROR) };
                let r = match t.get_mut(&h) {
                    Some(Native::Cnv(d)) => icuio::ucnv_convert(d, &mut s, &input),
                    _ if h == src => {
                        let mut d = s.try_clone()?;
                        icuio::ucnv_convert(&mut d, &mut s, &input)
                    }
                    _ => Err(icuio::U_ILLEGAL_ARGUMENT_ERROR),
                };
                t.insert(src, Native::Cnv(s));
                r.map(str_z)
            })
        }
        6 => Ok(names(icuio::ucnv_available())),
        7 => icuio::ucnv_aliases(&arg_bytes(args, ctx, 2)).map(names),
        8 => icuio::ucnv_standards().map(names),
        10 => {
            let to = arg_long(args, ctx, 2) == 0;
            let (src_b, src_u) = if to {
                (arg_bytes(args, ctx, 3), Vec::new())
            } else {
                let from = arg_long(args, ctx, 3);
                (Vec::new(), CNV_SESS.with(|s| s.borrow().get(&from).map(|x| x.out_u.clone()).unwrap_or_default()))
            };
            with_cnv(h, |c| {
                c.reset(to);
                Ok(())
            })
            .map(|_| {
                let id = NEXT.with(|n| {
                    let v = n.get();
                    n.set(v + 1);
                    v
                });
                CNV_SESS.with(|s| {
                    s.borrow_mut().insert(id, CnvSess { cnv: h, to, src_b, src_u, pos: 0, out_u: Vec::new(), out_b: Vec::new() })
                });
                Zval::Long(id)
            })
        }
        11 => CNV_SESS.with(|s| {
            let mut s = s.borrow_mut();
            let Some(x) = s.get_mut(&h) else { return Err(icuio::U_ILLEGAL_ARGUMENT_ERROR) };
            let stop = with_cnv(x.cnv, |c| {
                if x.to { c.to_step(&x.src_b, &mut x.pos, &mut x.out_u) } else { c.from_step(&x.src_u, &mut x.pos, &mut x.out_b) }
            })?;
            Ok(match stop {
                None => list(vec![Zval::Long(0)]),
                Some(st) => {
                    let cps: Vec<Zval> = char::decode_utf16(st.units.iter().copied())
                        .map(|c| Zval::Long(c.map(|c| c as i64).unwrap_or_else(|e| e.unpaired_surrogate() as i64)))
                        .collect();
                    let rest = if x.to { x.src_b[x.pos.min(x.src_b.len())..].to_vec() } else { Vec::new() };
                    list(vec![
                        Zval::Long(1),
                        Zval::Long(st.reason as i64),
                        Zval::Long(st.err as i64),
                        str_z(st.bytes),
                        list(cps),
                        Zval::Long(st.cp as i64),
                        str_z(rest),
                    ])
                }
            })
        }),
        12 => {
            let items = match args.get(2).map(|v| v.deref_clone()) {
                Some(Zval::Array(a)) => a.iter().map(|(_, v)| v.deref_clone()).collect::<Vec<_>>(),
                _ => Vec::new(),
            };
            CNV_SESS.with(|s| {
                let mut s = s.borrow_mut();
                let Some(x) = s.get_mut(&h) else { return Err(icuio::U_ILLEGAL_ARGUMENT_ERROR) };
                for v in items {
                    match (v, x.to) {
                        (Zval::Long(c), true) if c > 0xFFFF => {
                            x.out_u.push((((c - 0x10000) >> 10) | 0xD800) as u16);
                            x.out_u.push((((c - 0x10000) & 0x3FF) | 0xDC00) as u16);
                        }
                        (Zval::Long(c), true) => x.out_u.push(c as u16),
                        (Zval::Long(c), false) => x.out_b.push(c as u8),
                        (Zval::Str(b), true) => u8_next_units(b.as_bytes(), &mut x.out_u),
                        (Zval::Str(b), false) => x.out_b.extend_from_slice(b.as_bytes()),
                        _ => {}
                    }
                }
                Ok(Zval::Bool(true))
            })
        }
        13 => {
            CNV_SESS.with(|s| s.borrow_mut().remove(&h));
            Ok(Zval::Null)
        }
        _ => CNV_SESS.with(|s| s.borrow().get(&h).map(|x| str_z(x.out_b.clone())).ok_or(icuio::U_ILLEGAL_ARGUMENT_ERROR)),
    };
    Ok(ok_or_false(r))
}

// ------------------------------ Normalizer / IDNA ------------------------------

/// `__norm($op, $s, $form)`: 0 normalize → string | false; 1 isNormalized →
/// bool | false; 2 raw decomposition of the single code point in $s → [0]
/// not exactly one code point | [1] out of range | [2, string|null].
/// Failures: false with the status in `__intl_status()`.
pub fn norm(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let op = arg_long(args, ctx, 0);
    let text = arg_bytes(args, ctx, 1);
    let form = arg_long(args, ctx, 2);
    let r = match op {
        0 => icuio::norm_normalize(&text, form).map(str_z),
        1 => icuio::norm_is_normalized(&text, form).map(Zval::Bool),
        _ => {
            // U8_NEXT over the whole input: one (possibly ill-formed) unit?
            let (len, cp) = match std::str::from_utf8(&text) {
                _ if text.is_empty() => (1, None),
                Ok(s) => s.chars().next().map(|c| (c.len_utf8(), Some(c as i32))).unwrap_or((1, None)),
                Err(e) if e.valid_up_to() > 0 => {
                    let c = std::str::from_utf8(&text[..e.valid_up_to()]).unwrap_or("").chars().next();
                    (c.map_or(1, char::len_utf8), c.map(|c| c as i32))
                }
                Err(e) => (e.error_len().unwrap_or(text.len()), None),
            };
            Ok(if len != text.len() || text.is_empty() {
                list(vec![Zval::Long(0)])
            } else if let Some(cp) = cp {
                list(vec![Zval::Long(2), icuio::norm_raw_decomposition(cp, form).map(str_z).unwrap_or(Zval::Null)])
            } else {
                list(vec![Zval::Long(1)])
            })
        }
    };
    Ok(ok_or_false(r))
}
/// `__idn($domain, $options, $to_ascii)` → [result, isTransitionalDifferent,
/// errors] | null (result too long) | false (status in `__intl_status()`).
pub fn idn(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let d = arg_bytes(args, ctx, 0);
    let o = arg_long(args, ctx, 1) as u32;
    let ascii = args.get(2).is_some_and(convert::is_true_silent);
    Ok(ok_or_false(icuio::idna(&d, o, ascii).map(|r| match r {
        None => Zval::Null,
        Some(r) => list(vec![str_z(r.result), Zval::Bool(r.transitional_different), Zval::Long(r.errors as i64)]),
    })))
}
