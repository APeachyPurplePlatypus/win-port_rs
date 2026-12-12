//! Closing a popup: letting go of its window and of every control it made.

use crate::control_chain::{Controls, MadeControls};
use crate::control_copies::{sbutton_dtor_1050_81cd, sregion_dtor_1050_8285};
use crate::control_release::{
    scheck_box_dtor, sedit_box_dtor_1050_8171, slist_box_dtor, sradio_set_dtor_1050_80a3,
};
use crate::far_pointer::FarPointer;
use crate::game::Game;
use crate::host::{Drawing, SystemControls, WindowSystem};
use crate::popup::Popup;
use crate::window_making_copies::game_win_dtor_1050_8044;
use crate::window_object::DialogWindow;

/// Set in a popup's flags when its window is not its own to let go of: one it was given,
/// or one it has let go of already.
pub const LEAVES_WINDOW_FLAG: i16 = 0x10;

type ControlEnder<Host> = fn(&mut Host, &mut Controls, &mut DialogWindow, FarPointer);

/// The original's `Popup_close`: lets go of the popup's window, the first time only, then
/// of each kind of control it made, and leaves no popup current.
pub fn popup_close(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls),
    controls: &mut Controls,
    popup: &mut Popup,
) {
    if popup.flags & LEAVES_WINDOW_FLAG == 0 && popup.window_object.is_some() {
        game_win_dtor_1050_8044(host, &mut popup.window);
        popup.window_object = None;
        popup.flags |= LEAVES_WINDOW_FLAG;
    }
    let made = made_control_addresses(popup);
    // BUG(1995) B103: the controls take themselves out of the chain of the window let go of
    // above, as its parts were left, and of controls let go of before them, as theirs were.
    let window = &mut popup.window.dialog;
    if let Some(radios) = popup.radios.take() {
        sradio_set_dtor_1050_80a3(host, controls, window, radios.address, &radios.part);
    }
    end_made_controls(
        host,
        controls,
        window,
        popup.check_boxes.take(),
        scheck_box_dtor,
    );
    end_made_controls(
        host,
        controls,
        window,
        popup.edit_boxes.take(),
        sedit_box_dtor_1050_8171,
    );
    end_made_controls(
        host,
        controls,
        window,
        popup.button_controls.take(),
        sbutton_dtor_1050_81cd,
    );
    if let Some(list_box) = popup.list_box.take() {
        slist_box_dtor(host, controls, window, list_box.address);
    }
    end_made_controls(
        host,
        controls,
        window,
        popup.regions.take(),
        sregion_dtor_1050_8285,
    );
    for address in made {
        controls.let_go_of(address);
    }
    game.popup_is_current = false;
}

fn addresses_of<T>(made: &Option<MadeControls<T>>) -> Vec<FarPointer> {
    made.iter()
        .flat_map(|made| (0..made.parts.len()).map(|index| made.address_of(index)))
        .collect()
}

/// Where every control the popup made is kept.
fn made_control_addresses(popup: &Popup) -> Vec<FarPointer> {
    let singles = [
        popup.radios.map(|radios| radios.address),
        popup.list_box.map(|list_box| list_box.address),
    ];
    let mut addresses: Vec<FarPointer> = singles.into_iter().flatten().collect();
    addresses.extend(addresses_of(&popup.check_boxes));
    addresses.extend(addresses_of(&popup.edit_boxes));
    addresses.extend(addresses_of(&popup.button_controls));
    addresses.extend(addresses_of(&popup.regions));
    addresses
}

/// Ends controls made together, as the original's `delete[]` does: from the last to the
/// first.
fn end_made_controls<Host, T>(
    host: &mut Host,
    controls: &mut Controls,
    window: &mut DialogWindow,
    made: Option<MadeControls<T>>,
    end: ControlEnder<Host>,
) {
    let Some(made) = made else {
        return;
    };
    for index in (0..made.parts.len()).rev() {
        end(host, controls, window, made.address_of(index));
    }
}
