//! A press on a box of the dialogs that set up a game, held until the mouse's button comes
//! up: the box looks pressed in while the mouse is over it, and is chosen if the button
//! comes up there.

use crate::dialog_choices::{
    customize_track_mouse, set_difficulty_track_mouse, set_nations_track_mouse, NO_BOX,
};
use crate::drawn_text::{
    customize_draw_it, set_difficulty_draw_it, set_nations_draw_it, CustomizeChoices,
    CHOICES_IN_A_FAMILY, CUSTOMIZE_BOX_COUNT, CUSTOMIZE_CHOICE_COUNT,
};
use crate::game::{Game, DIFFICULTY_LEVEL_COUNT};
use crate::host::{Drawing, WindowSystem};
use crate::nation::EUROPEAN_NATION_COUNT;
use crate::screen_area::Rect;
use crate::window_classes::ChoiceWindowParts;
use crate::window_ref::WindowRef;
use crate::window_system::{
    copy_rect_to_screen_1030_e699, get_mouse_pos_for, screen_lbutton_pressed,
};

/// How far a pressed box's picture moves down and to the right.
const PRESSED_SHIFT: i16 = 3;
/// The colour the box shows where its picture has moved from.
const BEHIND_A_PRESSED_BOX: i16 = 0;

/// The original's `SetDifficulty_DoMessage`: follows a press on box `box_number` of the
/// dialog that asks how hard the game is to be, from one, until the button comes up; the
/// level is chosen if it comes up over that box. The dialog is then drawn afresh. A press
/// on no box does nothing.
///
/// Panics for a box past the five levels', whose place the original never sets.
pub fn set_difficulty_do_message(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    window: &ChoiceWindowParts,
    boxes: &[Rect; DIFFICULTY_LEVEL_COUNT],
    choice: &mut ChoiceOfOne,
    box_number: i16,
) {
    if box_number == NO_BOX {
        return;
    }
    let area = box_area(boxes, box_number, "SetDifficulty_DoMessage");
    let looks = follow_the_press(host, window, area, box_number, set_difficulty_track_mouse);
    choice.take(looks, box_number);
    let parts = &window.window;
    set_difficulty_draw_it(
        game,
        host,
        &parts.port,
        &window.picture,
        &parts.screen,
        boxes,
        choice.chosen,
    );
}

/// The original's `SetNations_DoMessage`: as [`set_difficulty_do_message`], for the dialog
/// that asks which European power to play.
///
/// Panics for a box past the four powers', whose place the original never sets.
pub fn set_nations_do_message(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    window: &ChoiceWindowParts,
    boxes: &[Rect; EUROPEAN_NATION_COUNT as usize],
    choice: &mut ChoiceOfOne,
    box_number: i16,
) {
    if box_number == NO_BOX {
        return;
    }
    let area = box_area(boxes, box_number, "SetNations_DoMessage");
    let looks = follow_the_press(host, window, area, box_number, set_nations_track_mouse);
    choice.take(looks, box_number);
    let parts = &window.window;
    set_nations_draw_it(
        game,
        host,
        &parts.port,
        &window.picture,
        &parts.screen,
        boxes,
        choice.chosen,
    );
}

/// The original's `SetDifficulty_LeftMouseClick`: a click at `x`, `y` in the dialog that
/// asks how hard the game is to be presses the box there, as
/// [`set_difficulty_do_message`]. The dialog is the window whose event is being handled.
///
/// Panics for a click on a box while no window's event is being handled, where the
/// original reads the box's place through a pointer to nothing.
pub fn set_difficulty_left_mouse_click(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    window: &ChoiceWindowParts,
    boxes: &[Rect; DIFFICULTY_LEVEL_COUNT],
    choice: &mut ChoiceOfOne,
    x: i16,
    y: i16,
) {
    let box_number = set_difficulty_track_mouse(x, y);
    refuse_a_box_of_no_window(game, box_number, "SetDifficulty_LeftMouseClick");
    set_difficulty_do_message(game, host, window, boxes, choice, box_number);
}

/// The original's `SetNations_LeftMouseClick`: as [`set_difficulty_left_mouse_click`],
/// for the dialog that asks which European power to play.
pub fn set_nations_left_mouse_click(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    window: &ChoiceWindowParts,
    boxes: &[Rect; EUROPEAN_NATION_COUNT as usize],
    choice: &mut ChoiceOfOne,
    x: i16,
    y: i16,
) {
    let box_number = set_nations_track_mouse(x, y);
    refuse_a_box_of_no_window(game, box_number, "SetNations_LeftMouseClick");
    set_nations_do_message(game, host, window, boxes, choice, box_number);
}

fn refuse_a_box_of_no_window(game: &Game, box_number: i16, routine: &str) {
    assert!(
        box_number == NO_BOX || game.event_window != WindowRef::NONE,
        "{routine} presses box {box_number} of no window"
    );
}

/// What a dialog that asks for one choice keeps of it: the box the mouse was last over, and
/// the box chosen, each from one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ChoiceOfOne {
    pub last_over: i16,
    pub chosen: i16,
}

impl ChoiceOfOne {
    fn take(&mut self, looks: Option<i16>, box_number: i16) {
        if let Some(last_over) = looks {
            self.last_over = last_over;
        }
        if looks == Some(box_number) {
            self.chosen = box_number;
        }
    }
}

/// What the dialog for customizing a game keeps of its choices: for each family of three
/// boxes, the box the mouse was last over, from one, and the box chosen, from nought; and
/// the family the mouse chose in last.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CustomizeState {
    pub last_over: [i16; CUSTOMIZE_CHOICE_COUNT],
    pub chosen_boxes: [i16; CUSTOMIZE_CHOICE_COUNT],
    pub chosen_family: i16,
}

/// The original's `Customize_DoMessage`: follows a press on box `box_number` of the dialog
/// for customizing a game, from one, until the button comes up; the box is chosen in its
/// family if it comes up over it. Either way the family of the press becomes the family
/// chosen in, and the dialog is drawn afresh. A press on no box does nothing.
///
/// Panics for a box past the dialog's twelve, which the original reads from whatever
/// follows them.
pub fn customize_do_message(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem),
    window: &ChoiceWindowParts,
    boxes: &[Rect; CUSTOMIZE_BOX_COUNT],
    state: &mut CustomizeState,
    box_number: i16,
) {
    if box_number == NO_BOX {
        return;
    }
    let area = box_area(boxes, box_number, "Customize_DoMessage");
    let looks = follow_the_press(host, window, area, box_number, |x, y| {
        customize_track_mouse(boxes, x, y)
    });
    let family = (box_number.wrapping_sub(1) / CHOICES_IN_A_FAMILY) as usize;
    if let Some(last_over) = looks {
        state.last_over[family] = last_over;
    }
    if looks == Some(box_number) {
        state.chosen_boxes[family] = box_number.wrapping_sub(1);
    }
    state.chosen_family = state.chosen_boxes[family] / CHOICES_IN_A_FAMILY;
    let parts = &window.window;
    let choices = CustomizeChoices {
        boxes,
        chosen_boxes: &state.chosen_boxes,
        chosen_family: state.chosen_family,
    };
    customize_draw_it(
        game,
        host,
        &parts.port,
        &window.picture,
        &parts.screen,
        &choices,
    );
}

/// The original's `Customize_LeftMouseClick`: a click at `x`, `y` in the dialog for
/// customizing a game presses the box there, as [`customize_do_message`]. The dialog is
/// the window whose event is being handled.
///
/// Panics while no window's event is being handled, where the original reads the boxes
/// through a pointer to nothing.
pub fn customize_left_mouse_click(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem),
    window: &ChoiceWindowParts,
    boxes: &[Rect; CUSTOMIZE_BOX_COUNT],
    state: &mut CustomizeState,
    x: i16,
    y: i16,
) {
    assert!(
        game.event_window != WindowRef::NONE,
        "Customize_LeftMouseClick looks for the boxes of no window"
    );
    let box_number = customize_track_mouse(boxes, x, y);
    customize_do_message(game, host, window, boxes, state, box_number);
}

fn box_area(boxes: &[Rect], box_number: i16, routine: &str) -> Rect {
    usize::try_from(box_number.wrapping_sub(1))
        .ok()
        .and_then(|index| boxes.get(index))
        .copied()
        .unwrap_or_else(|| {
            panic!(
                "{routine} is pressed on box {box_number} of the {}",
                boxes.len()
            )
        })
}

/// Follows the mouse until its button comes up, drawing the box pressed in when the mouse
/// comes over it and as it was when the mouse leaves. Gives the box the mouse was over at
/// the last look, or `None` where the button was up before the first.
fn follow_the_press(
    host: &mut (impl Drawing + WindowSystem),
    window: &ChoiceWindowParts,
    area: Rect,
    box_number: i16,
    box_under: impl Fn(i16, i16) -> i16,
) -> Option<i16> {
    const NOT_OWN_WINDOW: i8 = 0;
    const REMOVE_THE_CLICK: i8 = 1;
    const DO_NOT_WAIT: i8 = 0;
    let screen = &window.window.screen;
    let mut last_over = None;
    while screen_lbutton_pressed(host, screen, NOT_OWN_WINDOW, REMOVE_THE_CLICK, DO_NOT_WAIT) == 0 {
        let (x, y) = get_mouse_pos_for(host, screen);
        let over = box_under(x, y);
        if over != last_over.unwrap_or(NO_BOX) {
            if over == box_number {
                draw_pressed(host, window, &area);
            } else {
                draw_released(host, window, &area);
            }
        }
        last_over = Some(over);
    }
    last_over
}

fn draw_pressed(host: &mut (impl Drawing + WindowSystem), window: &ChoiceWindowParts, area: &Rect) {
    let moved_to = Rect {
        left: area.left.wrapping_add(PRESSED_SHIFT),
        top: area.top.wrapping_add(PRESSED_SHIFT),
        right: area.right.wrapping_add(1),
        bottom: area.bottom.wrapping_add(1),
    };
    let moved_from = Rect {
        right: area.right.wrapping_sub(PRESSED_SHIFT),
        bottom: area.bottom.wrapping_sub(PRESSED_SHIFT),
        ..*area
    };
    let port = &window.window.port;
    host.fill_area(port, area, BEHIND_A_PRESSED_BOX);
    host.copy_to_port(&window.picture, port, &moved_from, &moved_to);
    copy_rect_to_screen_1030_e699(host, port, &window.window.screen, Some(area));
}

fn draw_released(
    host: &mut (impl Drawing + WindowSystem),
    window: &ChoiceWindowParts,
    area: &Rect,
) {
    let port = &window.window.port;
    host.copy_to_port(&window.picture, port, area, area);
    copy_rect_to_screen_1030_e699(host, port, &window.window.screen, Some(area));
}
