//! The chain of controls a dialog window keeps: the window holds where its first control
//! is, and each control where the next one is.

use std::collections::BTreeMap;

use crate::control::{ctl_id_1060_abca, ctl_next_1060_abe3, Control};
use crate::far_pointer::FarPointer;
use crate::window_object::DialogWindow;

/// The controls of the game's windows, each found by where the original keeps it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Controls {
    by_address: BTreeMap<u32, Control>,
}

impl Controls {
    /// Keeps `control` at `address`, in place of any control kept there.
    pub fn keep_at(&mut self, address: FarPointer, control: Control) {
        self.by_address.insert(address.0, control);
    }

    /// The control at `address`, if one is kept there.
    pub fn get(&self, address: FarPointer) -> Option<&Control> {
        self.by_address.get(&address.0)
    }

    /// The control at `address`.
    ///
    /// Panics, naming `reader`, when none is kept there: the original would read whatever
    /// else is.
    fn at(&self, address: FarPointer, reader: &str) -> &Control {
        self.get(address).unwrap_or_else(|| {
            panic!(
                "{reader} reads a control at {:#010x}, where none is",
                address.0
            )
        })
    }

    /// The control at `address`, to change.
    ///
    /// Panics, naming `writer`, when none is kept there.
    fn at_mut(&mut self, address: FarPointer, writer: &str) -> &mut Control {
        self.by_address.get_mut(&address.0).unwrap_or_else(|| {
            panic!(
                "{writer} writes a control at {:#010x}, where none is",
                address.0
            )
        })
    }
}

/// The original's `DialogWin_AddControl`: puts the control at `added` after the last of
/// the window's controls, or first if the window has none. What the added control holds
/// as its next is left as it is.
pub fn dialog_win_add_control(
    controls: &mut Controls,
    window: &mut DialogWindow,
    added: FarPointer,
) {
    const ROUTINE: &str = "DialogWin_AddControl";
    if window.first_control == FarPointer::NONE {
        window.first_control = added;
        return;
    }
    let mut last = window.first_control;
    loop {
        let next = controls.at(last, ROUTINE).next;
        if next == FarPointer::NONE {
            break;
        }
        last = next;
    }
    controls.at_mut(last, ROUTINE).next = added;
}

/// The original's `DialogWin_RemoveControl`: takes the first control with the given id
/// out of the window's chain, if there is one. The control taken out keeps what it holds
/// as its next.
pub fn dialog_win_remove_control(controls: &mut Controls, window: &mut DialogWindow, id: i16) {
    const ROUTINE: &str = "DialogWin_RemoveControl";
    if window.first_control == FarPointer::NONE {
        return;
    }
    let first = controls.at(window.first_control, ROUTINE);
    if ctl_id_1060_abca(first) == id {
        window.first_control = first.next;
        return;
    }
    let mut before = window.first_control;
    loop {
        let candidate = ctl_next_1060_abe3(controls.at(before, ROUTINE));
        if candidate == FarPointer::NONE {
            return;
        }
        let candidate_control = controls.at(candidate, ROUTINE);
        if ctl_id_1060_abca(candidate_control) == id {
            let after = ctl_next_1060_abe3(candidate_control);
            controls.at_mut(before, ROUTINE).next = after;
            return;
        }
        before = candidate;
    }
}
