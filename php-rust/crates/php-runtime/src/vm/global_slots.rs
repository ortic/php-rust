//! The cross-unit global-variable registry (`seed_globals`) as the run time
//! extends it, kept apart from `mod.rs` (line cap).

use super::*;

impl<'m> Vm<'m> {
    /// Resolve (or create) the bottom-frame slot for global `$name` at run
    /// time — the `$GLOBALS[$name] = v` dynamic write path. A created slot
    /// joins the cross-unit registry, so later units' `$GLOBALS['name']` and
    /// `global $name` lower onto the same cell.
    pub(super) fn global_slot_by_name(&mut self, name: &[u8]) -> usize {
        if let Some(i) = self.seed_globals.iter().position(|n| n.as_ref() == name) {
            return i;
        }
        // A main-only run has an empty registry: seed it from the main func's
        // own slot names first so indices line up.
        if self.seed_globals.is_empty() {
            self.seed_globals =
                self.frames[0].func.slot_names.iter().map(|n| n.clone()).collect();
            if let Some(i) = self.seed_globals.iter().position(|n| n.as_ref() == name) {
                return i;
            }
            self.reserve_main_hidden_slots();
        }
        let i = self.seed_globals.len();
        self.seed_globals.push(name.to_vec().into_boxed_slice());
        if let Some(f) = self.frames.first_mut() {
            if f.slots.len() < self.seed_globals.len() {
                f.slots.resize_with(self.seed_globals.len(), || Zval::Undef);
            }
        }
        i
    }

    /// The main func's hidden slots (switch subjects, compound-assignment
    /// temps…) sit right after its named slots, so a global minted later
    /// (`$argv`/`$argc`, `$GLOBALS['new']`, an include's new top-level name)
    /// must not take their index: pad the registry over them with nameless
    /// entries (`LoadGlobals` already skips empty names).
    pub(super) fn reserve_main_hidden_slots(&mut self) {
        if let Some(f) = self.frames.first() {
            let n = (f.func.n_slots + f.func.max_temps) as usize;
            if self.seed_globals.len() < n {
                self.seed_globals.resize_with(n, Box::default);
            }
        }
    }
}
