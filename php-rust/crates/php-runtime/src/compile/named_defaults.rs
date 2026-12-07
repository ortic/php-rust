//! Literal defaults for builtin parameters that callers commonly SKIP with
//! named arguments (`str_getcsv($s, escape: '\\')` — Laravel's validation rule
//! parser). [`super::reorder_named_args`] fills such a hole with the default;
//! a parameter absent here keeps the hole unexpressible.

use crate::hir::{Expr, ExprKind};

pub(super) fn builtin_param_default(name: &[u8], idx: usize) -> Option<ExprKind> {
    let s = |b: &[u8]| Some(ExprKind::Str(b.into()));
    let i = |n: i64| Some(ExprKind::Int(n));
    match (name.to_ascii_lowercase().as_slice(), idx) {
        // str_getcsv($string, $separator, $enclosure, $escape)
        (b"str_getcsv", 1) => s(b","),
        (b"str_getcsv", 2) => s(b"\""),
        (b"str_getcsv", 3) => s(b"\\"),
        // json_decode($json, $associative = null, $depth = 512, $flags = 0)
        (b"json_decode", 1) => Some(ExprKind::Null),
        (b"json_decode", 2) => i(512),
        // json_encode($value, $flags = 0, $depth = 512)
        (b"json_encode", 1) => i(0),
        // htmlspecialchars/htmlentities($string, $flags = ENT_QUOTES |
        // ENT_SUBSTITUTE | ENT_HTML401, $encoding = null, $double_encode = true)
        (b"htmlspecialchars" | b"htmlentities", 1) => i(11),
        (b"htmlspecialchars" | b"htmlentities", 2) => Some(ExprKind::Null),
        (b"array_slice", 2) => Some(ExprKind::Null),
        (b"substr_count", 2) => i(0),
        (b"str_pad", 2) => s(b" "),
        (b"debug_backtrace", 0) => i(1),
        (b"http_build_query", 1) => s(b""),
        (b"http_build_query", 2) => Some(ExprKind::Null),
        // preg_match/preg_match_all($pattern, $subject, &$matches, $flags = 0, $offset = 0)
        (b"preg_match" | b"preg_match_all", 3) => i(0),
        _ => None,
    }
}

/// A hole before the last supplied argument takes the builtin's literal
/// default when one is declared above; others stay `None` (unexpressible).
pub(super) fn fill_holes(bname: &[u8], slots: &mut [Option<Expr>], line: u32) {
    let last = slots.iter().rposition(|s| s.is_some()).map_or(0, |p| p + 1);
    for (i, slot) in slots[..last].iter_mut().enumerate() {
        if slot.is_none() {
            *slot = builtin_param_default(bname, i).map(|kind| Expr { line, kind });
        }
    }
}

/// The index of a by-reference out-param (`preg_match`'s `&$matches`) that
/// the call skips while naming a later parameter (`offset: 3`): it must be
/// bound to a scratch variable, as php fills it anyway.
pub(super) fn skipped_out_param(bname: &[u8], argc: usize, named: &[(Box<[u8]>, Expr)], pnames: &[&[u8]]) -> Option<usize> {
    let (_, oi) = crate::vm::host_builtin_out_param(bname)?;
    let named_at = |n: &[u8]| pnames.iter().position(|p| *p == n);
    let later = named.iter().any(|(n, _)| named_at(n).is_some_and(|i| i > oi));
    (argc <= oi && later && !named.iter().any(|(n, _)| named_at(n) == Some(oi))).then_some(oi)
}

/// `named` plus `pnames[oi] => $scratch` for a [`skipped_out_param`].
pub(super) fn with_scratch(named: &[(Box<[u8]>, Expr)], scratch: Option<(usize, crate::hir::Slot)>, pnames: &[&[u8]], line: u32) -> Vec<(Box<[u8]>, Expr)> {
    let mut v = named.to_vec();
    if let Some((oi, slot)) = scratch {
        v.push((pnames[oi].into(), Expr { line, kind: ExprKind::Var(slot) }));
    }
    v
}
