//! `#[\Deprecated]` on a user function or method (PHP 8.4): the lowerer puts a
//! hidden `__deprecated_fn(label, attribute_args)` call at the start of the body
//! (lower/deprecated_attr.rs). Zend raises the E_USER_DEPRECATED from the call
//! (`zend_deprecated_function`), so it is attributed to the CALLER's file and line.

use super::*;

impl Vm<'_> {
    /// `__deprecated_fn(name, is_method, [message?, since?])`. A method is named
    /// after the frame's class, so a trait method reports the using class.
    pub(super) fn ho_deprecated_fn(&mut self, args: Vec<Zval>) -> Result<Zval, PhpError> {
        let top = self.frames.len() - 1;
        let name = match args.first() {
            Some(Zval::Str(s)) => s.as_bytes().to_vec(),
            _ => Vec::new(),
        };
        let mut msg = match (args.get(1), self.frames[top].class) {
            (Some(Zval::Bool(true)), Some(cid)) => [b"Method ", &self.classes[cid].name[..], b"::"].concat(),
            _ => b"Function ".to_vec(),
        };
        msg.extend_from_slice(&name);
        msg.extend_from_slice(b"() is deprecated");
        if let Some(Zval::Array(a)) = args.get(2).map(|a| a.deref_clone()) {
            // zend_attributes.c get_deprecation_suffix_from_attribute: " since X", then ", MESSAGE".
            let arg = |key: &[u8], idx: i64| match a.get(&Key::from_bytes(key)).or_else(|| a.get(&Key::Int(idx))) {
                Some(Zval::Str(s)) => Some(s.as_bytes().to_vec()),
                _ => None,
            };
            if let Some(since) = arg(b"since", 1) {
                msg.extend_from_slice(b" since ");
                msg.extend_from_slice(&since);
            }
            if let Some(m) = arg(b"message", 0).filter(|m| !m.is_empty()) {
                msg.extend_from_slice(b", ");
                msg.extend_from_slice(&m);
            }
        }
        self.flush_diags(self.cur_line(top))?;
        let saved = self.diag_from_caller.replace(top);
        let line = self.cur_line(top.saturating_sub(1));
        let r = self.raise_diagnostic(16384, &String::from_utf8_lossy(&msg), line);
        self.diag_from_caller = saved;
        r.map(|()| Zval::Null)
    }

    /// A generator's `#[\Deprecated]` is reported when the call creates the
    /// Generator (Zend checks it in the call), before its body ever runs, so it
    /// can't be a body prologue: run the attribute's argument thunk here.
    pub(super) fn deprecated_generator(&mut self) -> Result<(), PhpError> {
        let top = self.frames.len() - 1;
        let (func, module) = (self.frames[top].func, self.frames[top].module);
        let is_dep = |a: &&crate::bytecode::CompiledAttribute| a.name.strip_prefix(b"\\").unwrap_or(&a.name).eq_ignore_ascii_case(b"Deprecated");
        let Some(attr) = func.attributes.iter().find(is_dep) else { return Ok(()) };
        self.frames.push(Frame::new(&attr.args_thunk, module));
        let args = self.drive_to_return(top + 1)?;
        let is_method = Zval::Bool(self.frames[top].class.is_some());
        self.ho_deprecated_fn(vec![Zval::Str(PhpStr::new(func.name.to_vec())), is_method, args]).map(|_| ())
    }
}
