//! The routines that keep a dialog window's chain of controls give the same chains as the
//! original ones.
//!
//! Left out: chains that come back to a control already passed without the id sought
//! on the way, which neither the original nor the port ever gets to the end of.

use colonization_rules::control::Control;
use colonization_rules::control_chain::{
    dialog_win_add_control, dialog_win_remove_control, Controls,
};
use colonization_rules::far_pointer::FarPointer;
use colonization_rules::window_object::DialogWindow;
use original_check::assert_matches_original;

/// Matches `oracle/groups/control_chain.c`.
const CONTROL_COUNT: usize = 5;
const NO_CONTROL: i8 = -1;
const FIRST_ADDRESS: u32 = 0x1060_2000;
const ADDRESS_STEP: u32 = 0x1c;

/// Which control is a window's first and which comes after each, by number.
#[derive(Clone, Copy)]
struct Chain {
    first: i8,
    next: [i8; CONTROL_COUNT],
    ids: [i16; CONTROL_COUNT],
}

fn address_of(number: i8) -> FarPointer {
    if number == NO_CONTROL {
        return FarPointer::NONE;
    }
    FarPointer(FIRST_ADDRESS + ADDRESS_STEP * number as u32)
}

fn number_at(address: FarPointer) -> i8 {
    if address == FarPointer::NONE {
        return NO_CONTROL;
    }
    ((address.0 - FIRST_ADDRESS) / ADDRESS_STEP) as i8
}

fn extend_with_chain(bytes: &mut Vec<u8>, chain: &Chain) {
    bytes.extend(chain.first.to_le_bytes());
    for next in chain.next {
        bytes.extend(next.to_le_bytes());
    }
    for id in chain.ids {
        bytes.extend(id.to_le_bytes());
    }
}

fn window_and_controls(chain: &Chain) -> (DialogWindow, Controls) {
    let window = DialogWindow {
        first_control: address_of(chain.first),
        ..DialogWindow::default()
    };
    let mut controls = Controls::default();
    for number in 0..CONTROL_COUNT {
        let control = Control {
            id: chain.ids[number],
            next: address_of(chain.next[number]),
            ..Control::default()
        };
        controls.keep_at(address_of(number as i8), control);
    }
    (window, controls)
}

fn chain_of(window: &DialogWindow, controls: &Controls) -> Chain {
    let mut chain = Chain {
        first: number_at(window.first_control),
        next: [NO_CONTROL; CONTROL_COUNT],
        ids: [0; CONTROL_COUNT],
    };
    for number in 0..CONTROL_COUNT {
        let control = controls
            .get(address_of(number as i8))
            .expect("every control of a chain is kept");
        chain.next[number] = number_at(control.next);
        chain.ids[number] = control.id;
    }
    chain
}

/// No controls, one, some in and out of the order they are kept in, all of them, and
/// chains where controls outside the chain hold places of their own.
const LINKS: [(i8, [i8; CONTROL_COUNT]); 7] = [
    (NO_CONTROL, [NO_CONTROL; CONTROL_COUNT]),
    (NO_CONTROL, [1, 2, 3, 4, 0]),
    (0, [NO_CONTROL; CONTROL_COUNT]),
    (3, [2, 4, 1, NO_CONTROL, 0]),
    (0, [1, 2, NO_CONTROL, 4, NO_CONTROL]),
    (4, [1, 2, 3, NO_CONTROL, 0]),
    (2, [NO_CONTROL, 0, 1, 3, 4]),
];
/// Ids that all differ, ids that repeat, and ids at the ends of what 16 bits hold.
const IDS: [[i16; CONTROL_COUNT]; 3] = [
    [10, 11, 12, 13, 14],
    [7, 7, 0, 7, 0],
    [i16::MIN, -1, 0, 1, i16::MAX],
];

fn every_chain() -> Vec<Chain> {
    let mut chains = Vec::new();
    for (first, next) in LINKS {
        for ids in IDS {
            chains.push(Chain { first, next, ids });
        }
    }
    chains
}

#[test]
fn dialog_win_add_control_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for chain in every_chain() {
        for added in 0..CONTROL_COUNT as i16 {
            extend_with_chain(&mut oracle_input, &chain);
            oracle_input.extend(added.to_le_bytes());
            let (mut window, mut controls) = window_and_controls(&chain);
            dialog_win_add_control(&mut controls, &mut window, address_of(added as i8));
            extend_with_chain(&mut ported_results, &chain_of(&window, &controls));
        }
    }
    assert_matches_original("DialogWin_AddControl", &oracle_input, &ported_results);
}

#[test]
fn dialog_win_remove_control_matches_the_original() {
    const SOUGHT: [i16; 9] = [10, 12, 14, 7, 0, -1, i16::MIN, i16::MAX, 99];
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for chain in every_chain() {
        for id in SOUGHT {
            extend_with_chain(&mut oracle_input, &chain);
            oracle_input.extend(id.to_le_bytes());
            let (mut window, mut controls) = window_and_controls(&chain);
            dialog_win_remove_control(&mut controls, &mut window, id);
            extend_with_chain(&mut ported_results, &chain_of(&window, &controls));
        }
    }
    assert_matches_original("DialogWin_RemoveControl", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "DialogWin_AddControl reads a control at 0x10609999, where none is")]
fn a_chain_that_leads_where_no_control_is_stops_the_port() {
    let mut window = DialogWindow {
        first_control: FarPointer(0x1060_9999),
        ..DialogWindow::default()
    };
    dialog_win_add_control(&mut Controls::default(), &mut window, address_of(0));
}
