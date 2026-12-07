//! `clone $s ??= x`: mago parses it as `(clone $s) ??= x`, php's grammar as
//! `clone ($s ??= x)` (symfony EmojiTransliterator). Same for every
//! assignment operator.

use super::*;
use crate::hir::{Expr, ExprKind};
use mago_syntax::ast::{Assignment, Expression};

impl Lowerer<'_> {
    /// The assignment re-associated under `clone` when its target is a clone.
    pub(super) fn clone_of_assignment(&mut self, a: &Assignment, line: u32) -> Result<Option<Expr>, LowerError> {
        let Expression::Clone(c) = a.lhs else { return Ok(None) };
        let inner = Assignment { lhs: c.object, operator: a.operator.clone(), rhs: a.rhs };
        let assign = self.lower_expr(&Expression::Assignment(inner))?;
        Ok(Some(Expr { line, kind: ExprKind::Clone(Box::new(assign)) }))
    }
}
