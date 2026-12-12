//! Making the controls a popup is answered with: its items' controls, the regions of its
//! pictures, its boxes for typing in and its buttons.

use crate::arithmetic::max_ptr_1050_97d1;
use crate::button_setup::{ctl_init_button_1050_8ac8, ButtonPlace, ButtonSetup};
use crate::control::{
    checkbox_disable, link_derived_to_ctl, msset_eblimit, obj_forward_and_count,
    set_button_action_1050_8b2c, set_checked_1050_87a2, set_cur_item_1050_88f0, set_initial_focus,
    set_radio_dblclk_1050_88d6, set_region_click_1050_89cd, CheckBox,
};
use crate::control_chain::Controls;
use crate::control_copies::{sbutton_ctor_1050_8a75, sregion_ctor_1050_8908};
use crate::control_look::{
    set_button_font_1050_85b5, set_control_font_1050_8598, set_default_font_ref,
    set_editbox_font_1050_85ef,
};
use crate::control_making::{
    scheck_box_ctor, sedit_box_ctor_1050_89e7, slist_box_ctor, sradio_set_ctor_1050_87d1,
};
use crate::control_setups::{
    checkbox_init, listbox_init, radioset_init, sedit_box_init, sregion_init_1050_894a,
    ControlPlace,
};
use crate::event_table::Handler;
use crate::far_pointer::FarPointer;
use crate::game::Game;
use crate::host::{SystemControls, WindowSystem};
use crate::popup::{popup_button_y_size, popup_edit_y_size, Popup};
use crate::popup_lists::{
    EDIT_LETTER_LIMIT, EDIT_NEXT, EDIT_TYPED, HAS_LIST_FLAG, ITEM_FLAGS, ITEM_INDEX, ITEM_NEXT,
    ITEM_TEXT, PICTURE_NEXT,
};
use crate::popup_sizing::sprite_of;
use crate::screen_area::{rect_height_1050_83da, Rect};
use crate::text::{terminated_text, text_at};
use crate::window_making::dialog_part_of;
use crate::window_ref::WindowRef;
use crate::window_system::msget_text_length_1050_8391;

const ROUTINE: &str = "Popup_make_controls";

/// Set in a popup's flags once its controls are made: they are made once.
pub const CONTROLS_MADE_FLAG: i16 = 0x200;
/// Set in a popup's flags when its items are check boxes.
pub const CHECK_BOXES_FLAG: i16 = 4;
/// Set in an item's flags where it cannot be chosen, and where it is checked.
const GREYED_ITEM_FLAG: i16 = 1;
const CHECKED_ITEM_FLAG: i16 = 4;
/// What the text of an item that cannot be chosen starts with among radio buttons.
const GREYED_ITEM_MARK: &[u8] = b"!";
/// How many bytes the original has room for on its stack to mark an item's text in, with
/// the zero byte that ends it.
const MARKING_ROOM: usize = 0x80;

/// The most radio buttons a popup shows, and how many labels the original has room for.
const MOST_RADIO_BUTTONS: i16 = 0x28;
const RADIO_LABEL_SLOTS: usize = 0x29;

const LIST_BOX_ID: i16 = 0xa;
const EDIT_BOX_ID: i16 = 0x14;
const FIRST_BUTTON_ID: i16 = 0x64;
const FIRST_CHECK_BOX_ID: i16 = 0xc8;
const RADIO_SET_ID: i16 = 0xc8;
pub const FIRST_REGION_ID: i16 = 0x12c;

/// How much narrower than the widest item the radio buttons' area is.
const RADIO_AREA_TRIM: i16 = 5;
/// How far right of the widest label a box for typing in starts.
const EDIT_BOX_GAP: i16 = 6;
/// How much narrower than its letter limit of the widest letter a box for typing in is.
const EDIT_BOX_TRIM: i16 = 0xc;
const WIDEST_LETTER: &[u8] = b"W";
/// How far up and to the left of where the popup placed it a button is.
const BUTTON_SHIFT: i16 = 3;

/// The original's `radio_double_click`, `sprite_click` and `button_click`, which a popup's
/// radio buttons, pictures and buttons call.
pub const RADIO_DOUBLE_CLICK: Handler = Handler(0x1050_2c62);
pub const SPRITE_CLICK: Handler = Handler(0x1050_2cef);
pub const BUTTON_CLICK: Handler = Handler(0x1050_31dd);

/// The original's `Popup_make_controls`: makes the popup the current one, and, the first
/// time only, writes the controls of its font with its font, and makes its controls in its
/// window: a list box, a check box for each item or radio buttons for its items, as its
/// flags say, a region for each picture where it has no items, a box for each text to type
/// and its buttons; gives the keyboard first to its first box, its radio buttons or its last
/// own button, in that order of choice, and makes its last own button the window's OK
/// button. An item that cannot be chosen among radio buttons has its text marked as such
/// for good. The original's heap never runs out in the port, so every control is made.
pub fn popup_make_controls(
    game: &mut Game,
    host: &mut (impl SystemControls + WindowSystem),
    controls: &mut Controls,
    popup: &mut Popup,
) {
    game.popup_is_current = true;
    if popup.flags & CONTROLS_MADE_FLAG != 0 {
        return;
    }
    write_controls_with(game, popup.font_at);
    let has_check_boxes = popup.flags & CHECK_BOXES_FLAG != 0;
    let has_list_box = popup.flags & HAS_LIST_FLAG != 0;
    let radio_labels = if has_check_boxes || has_list_box {
        Vec::new()
    } else {
        popup.item_count = popup.item_count.min(MOST_RADIO_BUTTONS);
        radio_label_places(popup)
    };
    let window = popup_dialog_part(popup);
    if popup.item_count != 0 {
        if has_list_box {
            make_list_box(host, controls, popup, window);
        } else if has_check_boxes {
            make_check_boxes(host, controls, popup, window);
        } else {
            make_radio_buttons(host, controls, popup, window, &radio_labels);
        }
    }
    if popup.picture_count > 0 && popup.item_count == 0 {
        make_picture_regions(game, host, controls, popup, window);
    }
    if popup.first_edit.is_some() {
        make_edit_boxes(host, controls, popup, window);
    }
    make_buttons(game, host, controls, popup, window);
    give_the_keyboard_first(controls, popup);
    let ok_button = last_own_button(popup);
    link_derived_to_ctl(&mut popup.window.dialog, ok_button);
    popup.flags |= CONTROLS_MADE_FLAG;
}

fn write_controls_with(game: &mut Game, font: FarPointer) {
    set_control_font_1050_8598(game, font);
    set_button_font_1050_85b5(game, font);
    set_default_font_ref(game, font);
    set_editbox_font_1050_85ef(game, font);
}

/// Where the original keeps the dialog part of the popup's window object.
fn popup_dialog_part(popup: &Popup) -> WindowRef {
    let window = popup
        .window_object
        .unwrap_or_else(|| panic!("{ROUTINE} makes controls in a popup without a window"));
    dialog_part_of(window)
}

fn place_in<'a>(popup: &'a mut Popup, window: WindowRef, address: FarPointer) -> ControlPlace<'a> {
    ControlPlace {
        window: &mut popup.window.dialog,
        window_address: window,
        address,
    }
}

fn items(popup: &Popup) -> Vec<usize> {
    let mut items = Vec::new();
    let mut item = popup.first_item;
    while let Some(place) = item {
        items.push(place);
        item = popup.arena.place_at(place + ITEM_NEXT, ROUTINE);
    }
    items
}

fn item_text(popup: &Popup, item: usize) -> &[u8] {
    let text = popup
        .arena
        .place_at(item + ITEM_TEXT, ROUTINE)
        .unwrap_or_else(|| panic!("{ROUTINE} reads an item without text"));
    terminated_text(popup.arena.locked_memory(ROUTINE), text, ROUTINE)
}

/// Where the texts of all the popup's items are, the labels of its radio buttons.
fn radio_label_places(popup: &Popup) -> Vec<usize> {
    let items = items(popup);
    // BUG(1995) B102: the labels of all the items are kept, past the room for 41.
    if items.len() > RADIO_LABEL_SLOTS {
        panic!(
            "{ROUTINE} keeps the labels of {} items in room for {RADIO_LABEL_SLOTS}",
            items.len()
        );
    }
    items
        .into_iter()
        .map(|item| {
            popup
                .arena
                .place_at(item + ITEM_TEXT, ROUTINE)
                .unwrap_or_else(|| panic!("{ROUTINE} reads an item without text"))
        })
        .collect()
}

/// The popup's count of something to make, which below nought stops: the original asks
/// its heap for more than it has.
fn count_to_make(count: i16, what: &str) -> usize {
    usize::try_from(count).unwrap_or_else(|_| panic!("{ROUTINE} makes {count} {what}"))
}

fn make_list_box(
    host: &mut (impl SystemControls + WindowSystem),
    controls: &mut Controls,
    popup: &mut Popup,
    window: WindowRef,
) {
    let mut list_box = controls.make_control(slist_box_ctor);
    let left = popup.box_left.wrapping_add(popup.item_left);
    let top = popup.box_top.wrapping_add(popup.item_top);
    // BUG(1995) B107: a popup flagged as a list by its caller alone has no list size.
    let area = Rect {
        left,
        top,
        right: left.wrapping_add(popup.list_width),
        bottom: top.wrapping_add(popup.list_height),
    };
    let place = place_in(popup, window, list_box.address);
    listbox_init(
        controls,
        host,
        place,
        &mut list_box.part,
        LIST_BOX_ID,
        &area,
    );
    for item in items(popup) {
        let control = *controls.at(list_box.address, ROUTINE);
        obj_forward_and_count(host, &control, &mut list_box.part, item_text(popup, item));
    }
    popup.list_box = Some(list_box);
}

fn make_check_boxes(
    host: &mut (impl SystemControls + WindowSystem),
    controls: &mut Controls,
    popup: &mut Popup,
    window: WindowRef,
) {
    let count = count_to_make(popup.item_count, "check boxes");
    let construct: fn(&mut _, &mut CheckBox) = |control, _| scheck_box_ctor(control);
    let mut check_boxes = controls.make_controls(count, construct);
    let left = popup.box_left.wrapping_add(popup.item_left);
    let mut top = popup.box_top.wrapping_add(popup.item_top);
    for (index, item) in items(popup).into_iter().enumerate() {
        let (address, check_box) = check_boxes.part_at(index, ROUTINE);
        let text = item_text(popup, item).to_vec();
        let flags = popup.arena.number_at(item + ITEM_FLAGS, ROUTINE);
        let id = FIRST_CHECK_BOX_ID.wrapping_add(index as i16);
        let place = place_in(popup, window, address);
        checkbox_init(controls, host, place, check_box, id, left, top, &text);
        set_checked_1050_87a2(check_box, flags & CHECKED_ITEM_FLAG);
        if flags & GREYED_ITEM_FLAG != 0 {
            checkbox_disable(check_box);
        }
        top = top.wrapping_add(popup.row_height);
    }
    popup.check_boxes = Some(check_boxes);
}

/// Puts the mark of an item that cannot be chosen before its text, in the room the text was
/// kept with.
fn mark_greyed_items(popup: &mut Popup) {
    for item in items(popup) {
        if popup.arena.number_at(item + ITEM_FLAGS, ROUTINE) & GREYED_ITEM_FLAG == 0 {
            continue;
        }
        let marked = [GREYED_ITEM_MARK, item_text(popup, item)].concat();
        if marked.len() >= MARKING_ROOM {
            panic!(
                "{ROUTINE} marks an item of {} letters in room for {MARKING_ROOM} bytes",
                marked.len()
            );
        }
        let text = popup
            .arena
            .place_at(item + ITEM_TEXT, ROUTINE)
            .expect("the item's text was just read");
        popup.arena.set_text_at(text, &marked, ROUTINE);
    }
}

fn make_radio_buttons(
    host: &mut (impl SystemControls + WindowSystem),
    controls: &mut Controls,
    popup: &mut Popup,
    window: WindowRef,
    label_places: &[usize],
) {
    let mut radios = controls.make_control(sradio_set_ctor_1050_87d1);
    mark_greyed_items(popup);
    let one: i16 = 1;
    let rows = popup.columns.wrapping_add(popup.item_count).wrapping_sub(1)
        / *max_ptr_1050_97d1(&popup.columns, &one);
    let left = popup.box_left.wrapping_add(popup.item_left);
    let top = popup.box_top.wrapping_add(popup.item_top);
    let area = Rect {
        left,
        top,
        right: left
            .wrapping_add(popup.item_width)
            .wrapping_sub(RADIO_AREA_TRIM),
        bottom: top.wrapping_add(popup.row_height.wrapping_mul(rows)),
    };
    let shown = count_to_make(popup.item_count, "radio buttons");
    let labels: Vec<Vec<u8>> = label_places
        .get(..shown)
        .unwrap_or_else(|| {
            panic!(
                "{ROUTINE} shows {shown} radio buttons of {} labels",
                label_places.len()
            )
        })
        .iter()
        .map(|&text| terminated_text(popup.arena.locked_memory(ROUTINE), text, ROUTINE).to_vec())
        .collect();
    let names: Vec<&[u8]> = labels.iter().map(Vec::as_slice).collect();
    let columns = popup.columns;
    let place = place_in(popup, window, radios.address);
    radioset_init(
        controls,
        host,
        place,
        &mut radios.part,
        RADIO_SET_ID,
        &area,
        columns,
        &names,
    );
    set_radio_dblclk_1050_88d6(&mut radios.part, RADIO_DOUBLE_CLICK);
    if let Some(chosen) = popup.chosen_item {
        let index = popup.arena.number_at(chosen + ITEM_INDEX, ROUTINE);
        set_cur_item_1050_88f0(&mut radios.part, index);
    }
    popup.radios = Some(radios);
}

fn pictures(popup: &Popup) -> Vec<usize> {
    let mut pictures = Vec::new();
    let mut picture = popup.first_picture;
    while let Some(place) = picture {
        pictures.push(place);
        picture = popup.arena.place_at(place + PICTURE_NEXT, ROUTINE);
    }
    pictures
}

fn make_picture_regions(
    game: &Game,
    host: &mut (impl SystemControls + WindowSystem),
    controls: &mut Controls,
    popup: &mut Popup,
    window: WindowRef,
) {
    let count = count_to_make(popup.picture_count, "regions");
    let mut regions = controls.make_controls(count, |control, _| sregion_ctor_1050_8908(control));
    let left = popup.box_left.wrapping_add(popup.picture_left);
    let mut top = popup.box_top.wrapping_add(popup.picture_top);
    for (index, picture) in pictures(popup).into_iter().enumerate() {
        let height = rect_height_1050_83da(&sprite_of(game, popup, picture).bounds);
        let area = Rect {
            left,
            top,
            right: left.wrapping_add(popup.picture_width),
            bottom: top.wrapping_add(height),
        };
        let (address, region) = regions.part_at(index, ROUTINE);
        let id = FIRST_REGION_ID.wrapping_add(index as i16);
        let place = place_in(popup, window, address);
        sregion_init_1050_894a(controls, host, place, region, id, &area);
        set_region_click_1050_89cd(region, SPRITE_CLICK);
        top = top.wrapping_add(height).wrapping_add(popup.vertical_gap);
    }
    popup.regions = Some(regions);
}

fn edits(popup: &Popup) -> Vec<usize> {
    let mut edits = Vec::new();
    let mut edit = popup.first_edit;
    while let Some(place) = edit {
        edits.push(place);
        edit = popup.arena.place_at(place + EDIT_NEXT, ROUTINE);
    }
    edits
}

fn make_edit_boxes(
    host: &mut (impl SystemControls + WindowSystem),
    controls: &mut Controls,
    popup: &mut Popup,
    window: WindowRef,
) {
    let count = count_to_make(popup.edit_count, "boxes for typing in");
    let mut edit_boxes = controls.make_controls(count, sedit_box_ctor_1050_89e7);
    let font = popup.font;
    let left = popup
        .box_left
        .wrapping_add(popup.edit_left)
        .wrapping_add(popup.label_width)
        .wrapping_add(EDIT_BOX_GAP);
    for (index, edit) in edits(popup).into_iter().enumerate() {
        let letter_limit = popup.arena.number_at(edit + EDIT_LETTER_LIMIT, ROUTINE);
        let typed = popup
            .arena
            .place_at(edit + EDIT_TYPED, ROUTINE)
            .unwrap_or_else(|| panic!("{ROUTINE} reads a box for typing in without its text"));
        let text = terminated_text(popup.arena.locked_memory(ROUTINE), typed, ROUTINE).to_vec();
        // The original measures the width first: it works its arguments out from the last.
        let width = msget_text_length_1050_8391(host, &font, WIDEST_LETTER)
            .wrapping_mul(letter_limit)
            .wrapping_sub(EDIT_BOX_TRIM);
        let top = popup
            .box_top
            .wrapping_add(popup.edit_top)
            .wrapping_add(popup_edit_y_size(host, &font).wrapping_mul(index as i16));
        let (address, edit_box) = edit_boxes.part_at(index, ROUTINE);
        let place = place_in(popup, window, address);
        sedit_box_init(
            controls,
            host,
            place,
            edit_box,
            EDIT_BOX_ID,
            left,
            top,
            width,
            &text,
        );
        msset_eblimit(host, controls.at(address, ROUTINE), letter_limit);
    }
    popup.edit_boxes = Some(edit_boxes);
}

/// The label of the button at `index`: an own button's by what it does, then those the
/// popup was given.
fn button_label(game: &Game, popup: &Popup, index: usize) -> Vec<u8> {
    let own_buttons = popup.button_count as usize;
    if index < own_buttons {
        let command = popup.buttons[index].command;
        let label = usize::try_from(command)
            .ok()
            .and_then(|command| game.popup_labels.get(command))
            .unwrap_or_else(|| panic!("{ROUTINE} labels a button that does {command}"));
        return text_at(&game.text_pool, *label, ROUTINE).to_vec();
    }
    let extra = index - own_buttons;
    let label = popup
        .extra_button_labels
        .get(extra)
        .copied()
        .flatten()
        .unwrap_or_else(|| panic!("{ROUTINE} labels extra button {extra}, which has no label"));
    terminated_text(popup.arena.locked_memory(ROUTINE), label, ROUTINE).to_vec()
}

fn make_buttons(
    game: &Game,
    host: &mut (impl SystemControls + WindowSystem),
    controls: &mut Controls,
    popup: &mut Popup,
    window: WindowRef,
) {
    if popup.button_count == 0 {
        panic!("{ROUTINE} makes the buttons of a popup that has none of its own");
    }
    let all_buttons = popup.button_count.wrapping_add(popup.extra_button_count);
    let count = count_to_make(all_buttons, "buttons");
    if count > popup.buttons.len() {
        panic!(
            "{ROUTINE} places {count} buttons by {} slots",
            popup.buttons.len()
        );
    }
    let mut buttons = controls.make_controls(count, sbutton_ctor_1050_8a75);
    let font = popup.font;
    let top = popup
        .box_top
        .wrapping_add(popup.button_top)
        .wrapping_sub(BUTTON_SHIFT);
    for index in 0..count {
        let title = button_label(game, popup, index);
        let bottom = popup
            .box_top
            .wrapping_add(popup.button_top)
            .wrapping_add(popup_button_y_size(host, popup, &font))
            .wrapping_sub(BUTTON_SHIFT);
        let left = popup
            .box_left
            .wrapping_add(popup.buttons[index].x)
            .wrapping_sub(BUTTON_SHIFT);
        let setup = ButtonSetup {
            window,
            id: FIRST_BUTTON_ID.wrapping_add(index as i16),
            area: Rect {
                left,
                top,
                right: left.wrapping_add(popup.button_width),
                bottom,
            },
            title: &title,
        };
        let (address, button) = buttons.part_at(index, ROUTINE);
        let place = ButtonPlace { address, button };
        ctl_init_button_1050_8ac8(controls, host, place, &mut popup.window.dialog, &setup);
        set_button_action_1050_8b2c(button, BUTTON_CLICK);
    }
    popup.button_controls = Some(buttons);
}

/// Where the last of the popup's own buttons is kept.
fn last_own_button(popup: &Popup) -> FarPointer {
    let buttons = popup
        .button_controls
        .as_ref()
        .expect("the buttons were made just now");
    buttons.address_of(popup.button_count as usize - 1)
}

fn give_the_keyboard_first(controls: &mut Controls, popup: &Popup) {
    let first = match (&popup.edit_boxes, &popup.radios) {
        (Some(edit_boxes), _) => edit_boxes.first,
        (None, Some(radios)) => radios.address,
        (None, None) => last_own_button(popup),
    };
    controls.change_at(first, ROUTINE, set_initial_focus);
}
