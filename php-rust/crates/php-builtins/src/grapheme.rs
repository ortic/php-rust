//! `grapheme_*` builtins (ext/intl) over Unicode extended grapheme clusters
//! (UAX #29), matching ICU — the segmentation PHP uses. The `unicode-segmentation`
//! crate provides the same cluster boundaries (`graphemes(extended = true)`).
//!
//! Input is interpreted as UTF-8. Invalid UTF-8 fails the UTF-16 conversion
//! most functions perform (`null`/`false`, as `intl_convert_utf8_to_utf16`);
//! str_split and extract read a UTF-8 UText, where it clusters like U+FFFD. Case-insensitive variants
//! use Unicode default case folding (`to_lowercase`), matching ICU for the common
//! (ASCII / Latin) cases.

use php_runtime::Ctx;
use php_types::{convert, icuio, PhpArray, PhpError, PhpStr, Zval};
use unicode_segmentation::UnicodeSegmentation;

/// Fetch positional string arg `idx`, coerced to bytes.
fn bytes_at(args: &[Zval], ctx: &mut Ctx, idx: usize) -> Vec<u8> {
    args.get(idx)
        .map(|v| convert::to_zstr(v, ctx.diags).as_bytes().to_vec())
        .unwrap_or_default()
}

/// `grapheme_str_split(string $string, int $length = 1): array|false` — split
/// into chunks of `$length` grapheme clusters.
pub fn grapheme_str_split(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    if matches!(args.first().map(|v| v.deref_clone()), Some(Zval::Array(_))) {
        return Err(PhpError::TypeError("grapheme_str_split(): Argument #1 ($string) must be of type string, array given".to_string()));
    }
    let bytes = bytes_at(args, ctx, 0);
    let length = args.get(1).map(|v| convert::to_long_cast(v, ctx.diags)).unwrap_or(1);
    // PHP bounds $length to 1..=0x3FFFFFFF.
    if length < 1 || length > 0x3FFF_FFFF {
        return Err(PhpError::ValueError(
            "grapheme_str_split(): Argument #2 ($length) must be greater than 0 and less than or equal to 1073741823"
                .to_string(),
        ));
    }
    // Ill-formed bytes stay in the output, clustering like U+FFFD (ICU UText).
    let (text, orig_of) = lossy_origin(&bytes);
    let ends: Vec<usize> = text.grapheme_indices(true).map(|(b, g)| orig_of(b + g.len())).collect();
    let mut out = PhpArray::new();
    let mut from = 0;
    for chunk in ends.chunks(length as usize) {
        let to = chunk[chunk.len() - 1];
        let _ = out.append(Zval::Str(PhpStr::new(bytes[from..to].to_vec())));
        from = to;
    }
    Ok(Zval::Array(std::rc::Rc::new(out)))
}

/// `bytes` as ICU's UTF-8 UText reads it: each maximal ill-formed subpart is
/// one U+FFFD. Returns the decoded text and a map from a byte offset in it
/// (at a char boundary, or its end) back to the offset in `bytes`.
fn lossy_origin(bytes: &[u8]) -> (String, impl Fn(usize) -> usize) {
    let mut text = String::new();
    let mut origin: Vec<usize> = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let (good, bad) = match std::str::from_utf8(&bytes[i..]) {
            Ok(_) => (bytes.len() - i, 0),
            Err(e) => (e.valid_up_to(), e.error_len().unwrap_or(bytes.len() - i - e.valid_up_to())),
        };
        let t = std::str::from_utf8(&bytes[i..i + good]).unwrap_or("");
        for (k, c) in t.char_indices() {
            origin.push(i + k);
            text.push(c);
        }
        if bad > 0 {
            origin.push(i + good);
            text.push('\u{FFFD}');
        }
        i += good + bad;
    }
    let starts: Vec<usize> = text.char_indices().map(|(b, _)| b).collect();
    let n = bytes.len();
    (text, move |tb: usize| starts.binary_search(&tb).map_or(n, |ci| origin[ci]))
}

/// `__grapheme_extract($s, $size, $type, $offset)` → `[$string, $next]`, or
/// 1 (start not in the string) / 2 (no character start after it): the host half of `grapheme_extract` (the prelude wrapper checks the
/// arguments and writes `$next`). An offset inside a UTF-8 sequence moves
/// forward to the next character start; each ill-formed sequence is one
/// U+FFFD cluster, as ICU's UTF-8 UText sees it. `$type`: 0 count clusters,
/// 1 at most `$size` bytes, 2 at most `$size` code points (whole clusters).
pub fn grapheme_extract_host(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let bytes = bytes_at(args, ctx, 0);
    let size = args.get(1).map(|v| convert::to_long_cast(v, ctx.diags)).unwrap_or(0);
    let ty = args.get(2).map(|v| convert::to_long_cast(v, ctx.diags)).unwrap_or(0);
    let mut off = args.get(3).map(|v| convert::to_long_cast(v, ctx.diags)).unwrap_or(0);
    let len = bytes.len() as i64;
    if off < 0 {
        off += len;
    }
    if off < 0 || off >= len {
        return Ok(Zval::Long(1));
    }
    // Not U8_IS_SINGLE nor U8_IS_LEAD (0xC2..=0xF4): skip forward; running
    // off the end is "invalid input string" (status 2 for the prelude).
    let mut start = off as usize;
    while bytes[start] >= 0x80 && !(0xC2..=0xF4).contains(&bytes[start]) {
        start += 1;
        if start >= bytes.len() {
            return Ok(Zval::Long(2));
        }
    }
    let rest = &bytes[start..];
    let (text, orig_of) = lossy_origin(rest);
    let (mut end, mut taken, mut chars) = (0usize, 0i64, 0i64);
    for (gb, g) in text.grapheme_indices(true) {
        let g_end = orig_of(gb + g.len());
        let ok = match ty {
            1 => (g_end as i64) <= size,
            2 => chars + g.chars().count() as i64 <= size,
            _ => taken < size,
        };
        if !ok {
            break;
        }
        let _ = gb;
        end = g_end;
        taken += 1;
        chars += g.chars().count() as i64;
    }
    let mut out = PhpArray::new();
    let _ = out.append(Zval::Str(PhpStr::new(rest[..end].to_vec())));
    let _ = out.append(Zval::Long((start + end) as i64));
    Ok(Zval::Array(std::rc::Rc::new(out)))
}

// ------------- php 8.5.7 grapheme_string.c UTF-16 paths (ICU) -------------
// The prelude (intl.php) keeps php's argument checks and ASCII fast paths.

fn gr_err(e: icuio::GrErr) -> Zval {
    match e {
        icuio::GrErr::Offset => Zval::Long(-3),
        icuio::GrErr::Status(st, msg) => {
            let mut a = PhpArray::new();
            let _ = a.append(Zval::Long(st as i64));
            let _ = a.append(Zval::Str(PhpStr::new(msg.as_bytes().to_vec())));
            Zval::Array(std::rc::Rc::new(a))
        }
    }
}
fn long_at(args: &[Zval], ctx: &mut Ctx, idx: usize) -> i64 {
    args.get(idx).map(|v| convert::to_long_cast(v, ctx.diags)).unwrap_or(0)
}
fn true_at(args: &[Zval], idx: usize) -> bool {
    args.get(idx).is_some_and(convert::is_true_silent)
}
/// `__gr_ascii($s)`: grapheme_ascii_check (no byte > 0x7f, no "\r\n").
pub fn gr_ascii(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let s = bytes_at(args, ctx, 0);
    Ok(Zval::Bool(!s.iter().any(|&b| b > 0x7f) && !s.windows(2).any(|w| w == b"\r\n")))
}
/// `__gr_count($s)` → int | false | [status, message].
pub fn gr_count(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let s = bytes_at(args, ctx, 0);
    Ok(match icuio::gr_count(&s) {
        Ok(Some(n)) => Zval::Long(n),
        Ok(None) => Zval::Bool(false),
        Err(st) => gr_err(icuio::GrErr::Status(st, "Error converting input string to UTF-16")),
    })
}
/// `__gr_search($hay, $needle, $offset, $ci, $last, $locale)` → [grapheme
/// position | -1, UTF-16 offset | -1], -3 (offset error) or [status, message].
pub fn gr_search(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let (h, n, loc) = (bytes_at(args, ctx, 0), bytes_at(args, ctx, 1), bytes_at(args, ctx, 5));
    Ok(match icuio::gr_strpos(&h, &n, long_at(args, ctx, 2) as i32, true_at(args, 3), true_at(args, 4), &loc) {
        Ok((p, u)) => {
            let mut a = PhpArray::new();
            let _ = a.append(Zval::Long(p as i64));
            let _ = a.append(Zval::Long(u as i64));
            Zval::Array(std::rc::Rc::new(a))
        }
        Err(e) => gr_err(e),
    })
}
/// `__gr_substr($s, $start, $length)` → string | false | [status, message].
pub fn gr_substr(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let s = bytes_at(args, ctx, 0);
    Ok(match icuio::gr_substr(&s, long_at(args, ctx, 1) as i32, long_at(args, ctx, 2)) {
        Ok(Some(v)) => Zval::Str(PhpStr::new(v)),
        Ok(None) => Zval::Bool(false),
        Err(e) => gr_err(e),
    })
}
/// `__gr_lev($a, $b, $ins, $rep, $del, $locale)` → int | false | [status, message].
pub fn gr_lev(args: &[Zval], ctx: &mut Ctx) -> Result<Zval, PhpError> {
    let (a, b, loc) = (bytes_at(args, ctx, 0), bytes_at(args, ctx, 1), bytes_at(args, ctx, 5));
    Ok(match icuio::gr_levenshtein(&a, &b, long_at(args, ctx, 2), long_at(args, ctx, 3), long_at(args, ctx, 4), &loc) {
        Ok(Some(n)) => Zval::Long(n),
        Ok(None) => Zval::Bool(false),
        Err(e) => gr_err(e),
    })
}
