//! The chain of controls a dialog window keeps: the window holds where its first control
//! is, and each control where the next one is.

use std::collections::BTreeMap;

use crate::control::{ctl_id_1060_abca, ctl_next_1060_abe3, get_initial_focus, Button, Control};
use crate::far_pointer::FarPointer;
use crate::host::WindowSystem;
use crate::screen_area::Rect;
use crate::window_object::DialogWindow;
use crate::window_ref::{Screen, WindowRef};

/// The segment the port places the controls the original makes with `new` in: the
/// original takes them from its heap, and the segments of its own data stay far below
/// this one.
const NEW_CONTROLS_SEGMENT: u32 = 0x8000;
/// How far apart the controls made with `new` are placed, more than any of them takes.
const NEW_CONTROL_STRIDE: u32 = 0x40;
const NEW_CONTROL_PLACES: u32 = 0x1_0000 / NEW_CONTROL_STRIDE;

/// Where the port places the control made with `new` at `place` among them.
fn new_control_address(place: u32) -> FarPointer {
    let offset = place * NEW_CONTROL_STRIDE;
    FarPointer((NEW_CONTROLS_SEGMENT << 16) | offset)
}

/// Controls made together with `new[]`: where the first is kept, the others following it
/// in turn, and what each keeps after its control.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MadeControls<T> {
    pub first: FarPointer,
    pub parts: Vec<T>,
}

impl<T> MadeControls<T> {
    /// Where the control at `index` among them is kept.
    pub fn address_of(&self, index: usize) -> FarPointer {
        FarPointer(self.first.0 + index as u32 * NEW_CONTROL_STRIDE)
    }

    /// Where the control at `index` among them is kept, where there is one there.
    pub fn address_at(&self, index: i16) -> Option<FarPointer> {
        let index = usize::try_from(index).ok()?;
        (index < self.parts.len()).then(|| self.address_of(index))
    }

    /// Where the control at `index` among them is kept, and what it keeps after its
    /// control.
    ///
    /// Panics, naming `routine`, where there is no control at `index`: the original would
    /// reach past the controls it made.
    pub fn part_at(&mut self, index: usize, routine: &str) -> (FarPointer, &mut T) {
        let address = self.address_of(index);
        let count = self.parts.len();
        let part = self.parts.get_mut(index).unwrap_or_else(|| {
            panic!("{routine} reaches control {index} of the {count} it made together")
        });
        (address, part)
    }
}

/// A control made with `new`: where it is kept, and what it keeps after its control.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MadeControl<T> {
    pub address: FarPointer,
    pub part: T,
}

/// The controls of the game's windows, each found by where the original keeps it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Controls {
    by_address: BTreeMap<u32, Control>,
    /// What a button made with `new` keeps after its control, by the same address.
    new_buttons: BTreeMap<u32, Button>,
}

impl Controls {
    /// Makes a button, as the original's `new` does, built by `construct`, and gives where
    /// it is kept: the first place that no control made with `new` holds.
    ///
    /// Panics when every such place is held.
    pub fn make_button(&mut self, construct: fn(&mut Control, &mut Button)) -> FarPointer {
        let address = (0..NEW_CONTROL_PLACES)
            .map(new_control_address)
            .find(|address| self.get(*address).is_none())
            .unwrap_or_else(|| panic!("all {NEW_CONTROL_PLACES} places for new controls are held"));
        let mut control = Control::default();
        let mut button = Button::default();
        construct(&mut control, &mut button);
        self.keep_at(address, control);
        self.new_buttons.insert(address.0, button);
        address
    }

    /// Makes `count` controls together, as the original's `new[]` does, each built by
    /// `construct`, at the first places in a row that no control made with `new` holds.
    ///
    /// Panics when there are not so many such places in a row.
    pub fn make_controls<T: Default>(
        &mut self,
        count: usize,
        construct: fn(&mut Control, &mut T),
    ) -> MadeControls<T> {
        let is_free = |place: u32| self.get(new_control_address(place)).is_none();
        let first_place = (0..NEW_CONTROL_PLACES)
            .find(|&first| {
                (first..first + count as u32)
                    .all(|place| place < NEW_CONTROL_PLACES && is_free(place))
            })
            .unwrap_or_else(|| panic!("no {count} places for new controls are free in a row"));
        let mut made = MadeControls {
            first: new_control_address(first_place),
            parts: Vec::with_capacity(count),
        };
        for index in 0..count {
            let mut control = Control::default();
            let mut part = T::default();
            construct(&mut control, &mut part);
            self.keep_at(made.address_of(index), control);
            made.parts.push(part);
        }
        made
    }

    /// Makes a control, as the original's `new` does, built by `construct`, at the first
    /// place that no control made with `new` holds.
    ///
    /// Panics when every such place is held.
    pub fn make_control<T: Default>(
        &mut self,
        construct: fn(&mut Control, &mut T),
    ) -> MadeControl<T> {
        let mut made = self.make_controls(1, construct);
        MadeControl {
            address: made.first,
            part: made.parts.remove(0),
        }
    }

    /// Changes the control at `address` with `change`.
    ///
    /// Panics, naming `writer`, when none is kept there.
    pub fn change_at(
        &mut self,
        address: FarPointer,
        writer: &str,
        change: impl FnOnce(&mut Control),
    ) {
        change(self.at_mut(address, writer));
    }

    /// What the button made with `new` at `address` keeps after its control.
    ///
    /// Panics, naming `reader`, when no button was made there.
    pub fn new_button(&self, address: FarPointer, reader: &str) -> Button {
        *self.new_buttons.get(&address.0).unwrap_or_else(|| {
            panic!(
                "{reader} reads a button at {:#010x}, where none was made",
                address.0
            )
        })
    }

    /// Keeps `button` as what the button made with `new` at `address` keeps after its
    /// control.
    pub fn keep_new_button(&mut self, address: FarPointer, button: Button) {
        self.new_buttons.insert(address.0, button);
    }

    /// Keeps `control` at `address`, in place of any control kept there.
    pub fn keep_at(&mut self, address: FarPointer, control: Control) {
        self.by_address.insert(address.0, control);
    }

    /// Forgets the control at `address`, as freeing a control made with `new` does.
    pub fn let_go_of(&mut self, address: FarPointer) {
        self.by_address.remove(&address.0);
        self.new_buttons.remove(&address.0);
    }

    /// The control at `address`, if one is kept there.
    pub fn get(&self, address: FarPointer) -> Option<&Control> {
        self.by_address.get(&address.0)
    }

    /// The control at `address`, to set up: a new one where none is kept yet.
    fn at_or_new(&mut self, address: FarPointer) -> &mut Control {
        self.by_address.entry(address.0).or_default()
    }

    /// The control at `address`.
    ///
    /// Panics, naming `reader`, when none is kept there: the original would read whatever
    /// else is.
    pub(crate) fn at(&self, address: FarPointer, reader: &str) -> &Control {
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

/// The original's `DialogWin_SetDefaultControlFocus`: gives the keyboard to the first of
/// the window's controls that takes it when the window opens, or to the window's first
/// control when none does. Nothing is done for a window with no controls, or one whose
/// keys do not move between its controls.
pub fn dialog_win_set_default_control_focus(
    system: &mut impl WindowSystem,
    controls: &Controls,
    screen: &Screen,
    window: &DialogWindow,
) {
    let Some(default_control) = default_control_of(controls, window) else {
        return;
    };
    if window.keyboard_nav != 0 {
        system.focus_at_or_after(screen.window, controls, default_control);
    }
}

fn default_control_of(controls: &Controls, window: &DialogWindow) -> Option<FarPointer> {
    const READER: &str = "DialogWin_SetDefaultControlFocus";

    let mut address = window.first_control;
    while address != FarPointer::NONE {
        let control = controls.at(address, READER);
        if get_initial_focus(control) != 0 {
            return Some(address);
        }
        address = ctl_next_1060_abe3(control);
    }
    (window.first_control != FarPointer::NONE).then_some(window.first_control)
}

/// The original's `find_control`: where the first of the window's controls that takes
/// the keyboard when the window opens is, or nowhere if none does.
pub fn find_control(controls: &Controls, window: &DialogWindow) -> FarPointer {
    let mut address = window.first_control;
    while address != FarPointer::NONE {
        let control = controls.at(address, "find_control");
        if get_initial_focus(control) != 0 {
            return address;
        }
        address = ctl_next_1060_abe3(control);
    }
    FarPointer::NONE
}

/// The original's `controls_invalidate`: asks for each of the window's controls to be
/// painted.
pub fn controls_invalidate(
    system: &mut impl WindowSystem,
    controls: &Controls,
    window: &DialogWindow,
) {
    let mut address = window.first_control;
    while address != FarPointer::NONE {
        let control = controls.at(address, "controls_invalidate");
        system.invalidate_control(control.system_window);
        address = ctl_next_1060_abe3(control);
    }
}

/// The original's `controls_unlink_all`: goes along the window's chain and, for each
/// control it comes to, takes the first control with that control's id out of the chain.
pub fn controls_unlink_all(controls: &mut Controls, window: &mut DialogWindow) {
    const ROUTINE: &str = "controls_unlink_all";
    let mut address = window.first_control;
    while address != FarPointer::NONE {
        let id = ctl_id_1060_abca(controls.at(address, ROUTINE));
        dialog_win_remove_control(controls, window, id);
        address = controls.at(address, ROUTINE).next;
    }
}

/// What a control is set up with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ControlSetup {
    /// Where the original keeps the window the control is in.
    pub window: WindowRef,
    pub kind: i16,
    pub id: i16,
    pub area: Rect,
}

/// Sets the control at `address` up as one of `window` without a window of its own in
/// the system, and puts it at the end of the window's chain.
fn set_up_control(
    controls: &mut Controls,
    address: FarPointer,
    window: &mut DialogWindow,
    setup: &ControlSetup,
) {
    let control = controls.at_or_new(address);
    control.window = setup.window;
    control.kind = setup.kind;
    control.id = setup.id;
    control.area = setup.area;
    control.next = FarPointer::NONE;
    control.system_window = 0;
    control.initial_focus = 0;
    dialog_win_add_control(controls, window, address);
}

/// The original's `dlg_control_init_1010_edf9`: sets the control at `address` up as one of `window` and puts it
/// at the end of the window's chain.
pub fn dlg_control_init_1010_edf9(
    controls: &mut Controls,
    address: FarPointer,
    window: &mut DialogWindow,
    setup: &ControlSetup,
) {
    set_up_control(controls, address, window, setup);
}

/// The original's `dlg_control_init_1030_ec80`: sets the control at `address` up as one of `window` and puts it
/// at the end of the window's chain.
pub fn dlg_control_init_1030_ec80(
    controls: &mut Controls,
    address: FarPointer,
    window: &mut DialogWindow,
    setup: &ControlSetup,
) {
    set_up_control(controls, address, window, setup);
}

/// The original's `dlg_control_init_1040_b207`: sets the control at `address` up as one of `window` and puts it
/// at the end of the window's chain.
pub fn dlg_control_init_1040_b207(
    controls: &mut Controls,
    address: FarPointer,
    window: &mut DialogWindow,
    setup: &ControlSetup,
) {
    set_up_control(controls, address, window, setup);
}

/// The original's `dlg_control_init_1048_e633`: sets the control at `address` up as one of `window` and puts it
/// at the end of the window's chain.
pub fn dlg_control_init_1048_e633(
    controls: &mut Controls,
    address: FarPointer,
    window: &mut DialogWindow,
    setup: &ControlSetup,
) {
    set_up_control(controls, address, window, setup);
}

/// The original's `dlg_control_init_1050_9418`: sets the control at `address` up as one of `window` and puts it
/// at the end of the window's chain.
pub fn dlg_control_init_1050_9418(
    controls: &mut Controls,
    address: FarPointer,
    window: &mut DialogWindow,
    setup: &ControlSetup,
) {
    set_up_control(controls, address, window, setup);
}

/// The original's `dlg_control_init_1058_c3f6`: sets the control at `address` up as one of `window` and puts it
/// at the end of the window's chain.
pub fn dlg_control_init_1058_c3f6(
    controls: &mut Controls,
    address: FarPointer,
    window: &mut DialogWindow,
    setup: &ControlSetup,
) {
    set_up_control(controls, address, window, setup);
}

/// The original's `dlg_control_init_1060_6b92`: sets the control at `address` up as one of `window` and puts it
/// at the end of the window's chain.
pub fn dlg_control_init_1060_6b92(
    controls: &mut Controls,
    address: FarPointer,
    window: &mut DialogWindow,
    setup: &ControlSetup,
) {
    set_up_control(controls, address, window, setup);
}

/// The original's `dlg_control_init_1060_aa64`: sets the control at `address` up as one of `window` and puts it
/// at the end of the window's chain.
pub fn dlg_control_init_1060_aa64(
    controls: &mut Controls,
    address: FarPointer,
    window: &mut DialogWindow,
    setup: &ControlSetup,
) {
    set_up_control(controls, address, window, setup);
}

/// The original's `dlg_control_init_1068_e478`: sets the control at `address` up as one of `window` and puts it
/// at the end of the window's chain.
pub fn dlg_control_init_1068_e478(
    controls: &mut Controls,
    address: FarPointer,
    window: &mut DialogWindow,
    setup: &ControlSetup,
) {
    set_up_control(controls, address, window, setup);
}
