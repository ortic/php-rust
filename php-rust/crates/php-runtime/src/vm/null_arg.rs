//! Zend's rule for internal functions in coercive mode: `null` passed to a
//! non-nullable scalar parameter is deprecated ("Passing null to parameter
//! #N ($x) of type T is deprecated") and coerced, instead of a TypeError.
//! Prelude functions stand in for internal ones, so they follow it too.

use super::*;
use crate::hir::{HintKind, ScalarType, TypeHint};

impl Vm<'_> {
    /// The coerced value for a `null` argument `i` (0-based) of prelude
    /// function `f` hinted `hint`, after queuing the deprecation; `None`
    /// when the hint has no scalar member (the TypeError path stays).
    pub(super) fn internal_null_arg(&mut self, f: &Func, i: usize, hint: &TypeHint) -> Option<Zval> {
        if hint.nullable {
            return None;
        }
        let members: &[HintKind] = match &hint.kind {
            HintKind::Union(ms) => ms,
            k => std::slice::from_ref(k),
        };
        let has = |s: ScalarType| members.iter().any(|m| matches!(m, HintKind::Scalar(x) if *x == s));
        // zend_verify_weak_scalar_type_hint's preference order.
        let v = if has(ScalarType::Int) {
            Zval::Long(0)
        } else if has(ScalarType::Float) {
            Zval::Double(0.0)
        } else if has(ScalarType::String) {
            Zval::Str(PhpStr::new(Vec::new()))
        } else if has(ScalarType::Bool) {
            Zval::Bool(false)
        } else {
            return None;
        };
        let pname = f.param_names.get(i).map(|n| String::from_utf8_lossy(n).into_owned()).unwrap_or_default();
        self.diags.push(Diag::Deprecated(format!(
            "{}(): Passing null to parameter #{} (${}) of type {} is deprecated",
            self.qualified_callee_name(f),
            i + 1,
            pname,
            hint.display_name()
        )));
        Some(v)
    }
}
