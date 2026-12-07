//! `#[\Deprecated]` on a user function or method (PHP 8.4): a hidden
//! `__deprecated_fn(name, is_method, attribute_args)` call opens the body and
//! raises Zend's E_USER_DEPRECATED at the caller's line (vm/deprecated_attr.rs).

use crate::hir::{Expr, ExprKind, HirAttribute, Line, Stmt, StmtKind};

use super::*;

impl<'f> Lowerer<'f> {
    /// [`Self::lower_attributes`] for a function/method, prepending the
    /// deprecation prologue to `body` when `#[\Deprecated]` is present. Not for
    /// bodiless (abstract) methods nor generators: Zend reports a generator at
    /// the call, before its body first runs, which a prologue can't reproduce.
    pub(super) fn lower_fn_attributes(
        &mut self,
        lists: &mago_syntax::ast::Sequence<mago_syntax::ast::AttributeList>,
        body: Option<&mut Vec<Stmt>>,
        name: &[u8],
        is_method: bool,
        line: Line,
    ) -> Result<Vec<HirAttribute>, LowerError> {
        let attrs = self.lower_attributes(lists, line)?;
        if let (Some(body), Some(a)) = (body, attrs.iter().find(|a| a.name.strip_prefix(b"\\").unwrap_or(&a.name).eq_ignore_ascii_case(b"Deprecated"))) {
            let args = vec![
                Expr { line, kind: ExprKind::Str(name.into()) },
                Expr { line, kind: ExprKind::Bool(is_method) },
                a.args_expr.clone(),
            ];
            let kind = ExprKind::Call { name: b"__deprecated_fn".to_vec().into(), fallback: None, args, named: Vec::new() };
            body.insert(0, Stmt { line, kind: StmtKind::Expr(Expr { line, kind }) });
        }
        Ok(attrs)
    }
}
