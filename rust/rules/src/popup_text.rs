//! Starts a popup from its description in a text among the program's resources: lines of
//! text, then the items to choose from or the boxes to type in, with directives that start
//! with `@` setting the popup's title, buttons, size, font and kind of list.

use crate::control_chain::Controls;
use crate::drawing::Font;
use crate::far_pointer::FarPointer;
use crate::game::Game;
use crate::held_text_lines::read_line;
use crate::host::{Drawing, Resources, SystemControls, WindowSystem};
use crate::message_arguments::{expand_text_template, NAME_SLOT_BYTES, NAME_SLOT_COUNT};
use crate::popup::{popup_set_columns, popup_set_font, popup_set_height, popup_set_width, Popup};
use crate::popup_lists::{
    popup_button, popup_check, popup_edit, popup_item, popup_set_list, popup_set_title,
    popup_string,
};
use crate::popup_making::{popup_init, PopupPlace};
use crate::popup_window::popup_owner_screen_mut;
use crate::system_resources::{
    mslock_resource_1050_8dc2, msrelease_resource_1050_8e1e, msunlock_resource_1050_8e02,
    resource_find_1050_8d9c, ResourceRef,
};
use crate::text::{append_text, terminated_text, TERMINATOR};
use crate::text_edit::atol_1050_8de2;
use crate::text_reader::TEXT_KIND;
use crate::window_classes::ReportWindowParts;
use crate::window_system::win_disable_1050_8c93;

const ROUTINE: &str = "Popup_start";

/// What [`popup_start`] gives when it started the popup, and when it found no text to start
/// it from.
pub const POPUP_STARTED: i16 = 0;
pub const NO_POPUP_TEXT: i16 = 1;

/// Where the original keeps the small font a popup's text may ask for.
pub const SMALL_POPUP_FONT: FarPointer = FarPointer((34 << 16) | 0x24ec);

const RESOURCE_NAME_BYTES: usize = 0x20;
const TYPED_TEXT_BYTES: usize = 0x50;
const EXPANDED_LINE_BYTES: usize = 0x100;

/// The one letter past the plain ones whose class the table holds: read as -1, it is the
/// table's first entry, the class of the end of a file.
const END_OF_FILE_CLASS: u8 = 0xff;

const DIRECTIVE_MARK: u8 = b'@';
const VALUE_MARK: u8 = b'=';
/// Set in a popup's flags by `@CHECKBOX`: its items are check boxes, each answering for
/// itself.
const CHECK_BOX_FLAGS: i16 = 5;
pub(crate) const CHECK_BOX_FLAG: i16 = 4;
/// How many rows the list of a popup that asks for one shows.
const LIST_ROWS: i16 = 0x10;
/// How many letters a box for typing in takes when neither the caller nor the text says.
const LETTER_LIMIT_WHEN_NONE_GIVEN: i16 = 5;
const NOT_CHECKED: i16 = 0;

/// What a popup is started from: the name of its text; the item to start chosen, or for a
/// popup with boxes for typing in how many letters they take, nought to let the text say;
/// and, for a popup with boxes for typing in, the text its first box starts with.
#[derive(Clone, Copy, Debug)]
pub struct PopupText<'text> {
    pub name: &'text [u8],
    pub chosen: i16,
    pub typed: Option<&'text [u8]>,
}

/// The fonts a popup may be written in: the one popups are written in, and the small one
/// its text may ask for.
#[derive(Clone, Copy, Debug)]
pub struct PopupFonts {
    pub normal: Font,
    pub small: Font,
}

/// Which part of the description the lines being read belong to. An empty line moves on to
/// the next part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    Text,
    Choices,
    Ended,
}

impl Part {
    fn after_an_empty_line(self) -> Part {
        match self {
            Part::Text => Part::Choices,
            Part::Choices | Part::Ended => Part::Ended,
        }
    }
}

/// What reading the description has settled so far.
struct Reading<'text> {
    part: Part,
    chosen: i16,
    given_typed: Option<&'text [u8]>,
    typed: [u8; TYPED_TEXT_BYTES],
    next_item_id: i16,
}

/// The original's `Popup_start`: starts a popup afresh from the description in the text of
/// the given name, with the window that owns popups taking no input. Gives
/// [`NO_POPUP_TEXT`] where there is no such text, and [`POPUP_STARTED`] otherwise.
#[allow(clippy::too_many_arguments)]
pub fn popup_start(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    popup: &mut Popup,
    text: PopupText,
    place: PopupPlace,
    kind: i16,
    fonts: PopupFonts,
) -> i16 {
    win_disable_1050_8c93(host, popup_owner_screen_mut(game, report, ROUTINE));
    let mut name = [TERMINATOR; RESOURCE_NAME_BYTES];
    append_text(&mut name, text.name, ROUTINE);
    let resource = resource_find_1050_8d9c(host, &TEXT_KIND, &mut name);
    if resource == ResourceRef::NONE {
        return NO_POPUP_TEXT;
    }
    let held_at = mslock_resource_1050_8dc2(host, resource);
    if held_at == FarPointer::NONE {
        return NO_POPUP_TEXT;
    }
    let mut description = vec![0; host.resource_size(resource) as usize];
    host.copy_resource_bytes(held_at, &mut description);
    popup_init(game, host, controls, popup, place, kind, fonts.normal);
    let mut reading = Reading {
        part: Part::Text,
        chosen: text.chosen,
        given_typed: text.typed,
        typed: [TERMINATOR; TYPED_TEXT_BYTES],
        next_item_id: 0,
    };
    if let Some(typed) = text.typed {
        append_text(&mut reading.typed, typed, ROUTINE);
    }
    read_line(&mut game.held_text_lines, FarPointer::NONE, &[]);
    while reading.part != Part::Ended {
        let mut line = *read_line(&mut game.held_text_lines, held_at, &description)
            .expect("a held text always gives a line");
        let length = terminated_text(&line, 0, ROUTINE).len();
        if length == 0 {
            reading.part = reading.part.after_an_empty_line();
        } else if line[0] == DIRECTIVE_MARK {
            follow_directive(game, host, popup, &mut reading, &mut line[1..], fonts);
        } else {
            add_line(game, host, popup, &mut reading, &mut line);
        }
    }
    msunlock_resource_1050_8e02(host, resource);
    msrelease_resource_1050_8e1e(host, resource);
    POPUP_STARTED
}

/// The original's `text_dialog_plain_1008_db4e`: starts a popup afresh from the description in the text of the given
/// name, in a window of its own, with the item given chosen and the flags given. Gives what
/// [`popup_start`] gives.
#[allow(clippy::too_many_arguments)]
pub fn text_dialog_plain_1008_db4e(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    popup: &mut Popup,
    name: &[u8],
    chosen: i16,
    kind: i16,
    fonts: PopupFonts,
) -> i16 {
    let text = PopupText {
        name,
        chosen,
        typed: None,
    };
    popup_start(
        game,
        host,
        controls,
        report,
        popup,
        text,
        PopupPlace::default(),
        kind,
        fonts,
    )
}

/// The original's `text_dialog_plain_1010_ef3c`: starts a popup afresh from the description in the text of the given
/// name, in a window of its own, with the item given chosen and the flags given. Gives what
/// [`popup_start`] gives.
#[allow(clippy::too_many_arguments)]
pub fn text_dialog_plain_1010_ef3c(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    popup: &mut Popup,
    name: &[u8],
    chosen: i16,
    kind: i16,
    fonts: PopupFonts,
) -> i16 {
    let text = PopupText {
        name,
        chosen,
        typed: None,
    };
    popup_start(
        game,
        host,
        controls,
        report,
        popup,
        text,
        PopupPlace::default(),
        kind,
        fonts,
    )
}

/// The original's `text_dialog_plain_1018_b4bd`: starts a popup afresh from the description in the text of the given
/// name, in a window of its own, with the item given chosen and the flags given. Gives what
/// [`popup_start`] gives.
#[allow(clippy::too_many_arguments)]
pub fn text_dialog_plain_1018_b4bd(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    popup: &mut Popup,
    name: &[u8],
    chosen: i16,
    kind: i16,
    fonts: PopupFonts,
) -> i16 {
    let text = PopupText {
        name,
        chosen,
        typed: None,
    };
    popup_start(
        game,
        host,
        controls,
        report,
        popup,
        text,
        PopupPlace::default(),
        kind,
        fonts,
    )
}

/// The original's `text_dialog_plain_1020_ad27`: starts a popup afresh from the description in the text of the given
/// name, in a window of its own, with the item given chosen and the flags given. Gives what
/// [`popup_start`] gives.
#[allow(clippy::too_many_arguments)]
pub fn text_dialog_plain_1020_ad27(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    popup: &mut Popup,
    name: &[u8],
    chosen: i16,
    kind: i16,
    fonts: PopupFonts,
) -> i16 {
    let text = PopupText {
        name,
        chosen,
        typed: None,
    };
    popup_start(
        game,
        host,
        controls,
        report,
        popup,
        text,
        PopupPlace::default(),
        kind,
        fonts,
    )
}

/// The original's `text_dialog_plain_1028_e509`: starts a popup afresh from the description in the text of the given
/// name, in a window of its own, with the item given chosen and the flags given. Gives what
/// [`popup_start`] gives.
#[allow(clippy::too_many_arguments)]
pub fn text_dialog_plain_1028_e509(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    popup: &mut Popup,
    name: &[u8],
    chosen: i16,
    kind: i16,
    fonts: PopupFonts,
) -> i16 {
    let text = PopupText {
        name,
        chosen,
        typed: None,
    };
    popup_start(
        game,
        host,
        controls,
        report,
        popup,
        text,
        PopupPlace::default(),
        kind,
        fonts,
    )
}

/// The original's `text_dialog_plain_1030_ef1a`: starts a popup afresh from the description in the text of the given
/// name, in a window of its own, with the item given chosen and the flags given. Gives what
/// [`popup_start`] gives.
#[allow(clippy::too_many_arguments)]
pub fn text_dialog_plain_1030_ef1a(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    popup: &mut Popup,
    name: &[u8],
    chosen: i16,
    kind: i16,
    fonts: PopupFonts,
) -> i16 {
    let text = PopupText {
        name,
        chosen,
        typed: None,
    };
    popup_start(
        game,
        host,
        controls,
        report,
        popup,
        text,
        PopupPlace::default(),
        kind,
        fonts,
    )
}

/// The original's `text_dialog_plain_1048_e7f3`: starts a popup afresh from the description in the text of the given
/// name, in a window of its own, with the item given chosen and the flags given. Gives what
/// [`popup_start`] gives.
#[allow(clippy::too_many_arguments)]
pub fn text_dialog_plain_1048_e7f3(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    popup: &mut Popup,
    name: &[u8],
    chosen: i16,
    kind: i16,
    fonts: PopupFonts,
) -> i16 {
    let text = PopupText {
        name,
        chosen,
        typed: None,
    };
    popup_start(
        game,
        host,
        controls,
        report,
        popup,
        text,
        PopupPlace::default(),
        kind,
        fonts,
    )
}

/// Does what a directive says. One the original does not know ends the description.
fn follow_directive(
    game: &Game,
    host: &mut impl WindowSystem,
    popup: &mut Popup,
    reading: &mut Reading,
    directive: &mut [u8],
    fonts: PopupFonts,
) {
    let name = terminated_text(directive, 0, ROUTINE);
    if name.eq_ignore_ascii_case(b"OPTIONS") || name == b"PROMPT" {
        reading.part = Part::Choices;
    } else if name.eq_ignore_ascii_case(b"TEXT") {
        reading.part = Part::Text;
    } else if starts_with_in_either_case(name, b"TITLE") {
        let title = expanded(game, value_after_mark(directive));
        popup_set_title(popup, terminated_text(&title, 0, ROUTINE));
    } else if starts_with_in_either_case(name, b"BUTTON") {
        let label = expanded(game, value_after_mark(directive));
        popup_button(popup, terminated_text(&label, 0, ROUTINE));
    } else if starts_with_in_either_case(name, b"COLUMNS") {
        popup_set_columns(popup, number_in(directive));
    } else if starts_with_in_either_case(name, b"HEIGHT") {
        popup_set_height(popup, number_in(directive));
    } else if name.eq_ignore_ascii_case(b"SMALLFONT") {
        popup_set_font(host, popup, SMALL_POPUP_FONT, fonts.small);
    } else if starts_with_in_either_case(name, b"Y") {
        popup.requested_top = number_in(directive);
    } else if starts_with_in_either_case(name, b"X") {
        popup.requested_left = number_in(directive);
    } else if starts_with_in_either_case(name, b"WIDTH") {
        popup_set_width(popup, number_in(directive));
    } else if starts_with_in_either_case(name, b"LENGTH") {
        choose_unless_chosen(reading, directive);
    } else if starts_with_in_either_case(name, b"CHECKBO") {
        popup.flags |= CHECK_BOX_FLAGS;
    } else if starts_with_in_either_case(name, b"LISTBOX") {
        let font = popup.font;
        let width = popup.width;
        popup_set_list(host, popup, &font, LIST_ROWS, width);
    } else if starts_with_in_either_case(name, b"DEFAULT") {
        match reading.given_typed {
            Some(given) => {
                let typed = terminated_text(value_after_mark(directive), 0, ROUTINE);
                if given.is_empty() {
                    reading.typed[0] = TERMINATOR;
                    append_text(&mut reading.typed, typed, ROUTINE);
                }
            }
            None => choose_unless_chosen(reading, directive),
        }
    } else {
        reading.part = Part::Ended;
    }
}

/// Adds a line that is not a directive: to the popup's text, or as an item or a box for
/// typing in, as the part being read says.
fn add_line(
    game: &Game,
    host: &mut impl WindowSystem,
    popup: &mut Popup,
    reading: &mut Reading,
    line: &mut [u8],
) {
    let text = expanded(game, line);
    let text = terminated_text(&text, 0, ROUTINE);
    match reading.part {
        Part::Text => {
            popup_string(popup, text);
        }
        Part::Choices if reading.given_typed.is_some() => {
            add_box_for_typing(game, host, popup, reading, text);
        }
        Part::Choices => {
            add_item(host, popup, reading, text);
        }
        Part::Ended => {}
    }
}

/// Adds a box for typing in, labelled with `label`. The first starts with the text given or
/// the text's default; each after it with what its name slot holds.
fn add_box_for_typing(
    game: &Game,
    host: &mut impl WindowSystem,
    popup: &mut Popup,
    reading: &mut Reading,
    label: &[u8],
) {
    if reading.chosen == 0 {
        reading.chosen = LETTER_LIMIT_WHEN_NONE_GIVEN;
    }
    let starting_text = if popup.edit_count == 0 {
        &reading.typed[..]
    } else {
        name_slot(game, popup.edit_count)
    };
    let starting_text = terminated_text(starting_text, 0, ROUTINE);
    let font = popup.font;
    popup_edit(
        host,
        popup,
        &font,
        label,
        Some(starting_text),
        reading.chosen,
    );
}

fn name_slot(game: &Game, slot: i16) -> &[u8] {
    let index = usize::try_from(slot)
        .ok()
        .filter(|index| *index < NAME_SLOT_COUNT)
        .unwrap_or_else(|| {
            panic!("{ROUTINE} reads name slot {slot} of the {NAME_SLOT_COUNT} there are")
        });
    &game.message_arguments.names[index * NAME_SLOT_BYTES..][..NAME_SLOT_BYTES]
}

/// Adds an item, a check box where the popup's items are check boxes, and makes it the
/// chosen one where its id is the one to choose.
fn add_item(host: &mut impl WindowSystem, popup: &mut Popup, reading: &mut Reading, text: &[u8]) {
    let font = popup.font;
    let id = reading.next_item_id;
    let item = if popup.flags & CHECK_BOX_FLAG != 0 {
        popup_check(host, popup, &font, text, id, NOT_CHECKED)
    } else {
        popup_item(host, popup, &font, text, id)
    };
    if id == reading.chosen {
        popup.chosen_item = Some(item);
    }
    reading.next_item_id = id.wrapping_add(1);
}

/// Takes the number in the directive as the item to choose, unless one is chosen already.
fn choose_unless_chosen(reading: &mut Reading, directive: &[u8]) {
    let number = text_from_first_digit(directive);
    if reading.chosen == 0 {
        reading.chosen = atol_1050_8de2(number);
    }
}

/// The text with the message's names and numbers put in its places.
fn expanded(game: &Game, template: &mut [u8]) -> [u8; EXPANDED_LINE_BYTES] {
    let mut text = [TERMINATOR; EXPANDED_LINE_BYTES];
    expand_text_template(game, template, &mut text);
    text
}

/// What follows the first `=` of a directive; nothing where it has none.
fn value_after_mark(directive: &mut [u8]) -> &mut [u8] {
    let length = terminated_text(directive, 0, ROUTINE).len();
    let start = directive[..length]
        .iter()
        .position(|letter| *letter == VALUE_MARK)
        .map_or(length, |mark| mark + 1);
    &mut directive[start..]
}

/// The number at the first digit of a directive, nought where it has none.
fn number_in(directive: &[u8]) -> i16 {
    atol_1050_8de2(text_from_first_digit(directive))
}

/// The directive from its first digit on; its end where it has none.
///
/// Panics at a letter from 0x80 to 0xfe: the original looks each letter up in the table of
/// character classes by its signed value plus one, which for those lies before the table.
fn text_from_first_digit(directive: &[u8]) -> &[u8] {
    let length = terminated_text(directive, 0, ROUTINE).len();
    let start = directive[..length]
        .iter()
        .position(|letter| {
            assert!(
                letter.is_ascii() || *letter == END_OF_FILE_CLASS,
                "{ROUTINE} looks up character {letter:#04x}, which lies before the table of \
                 character classes"
            );
            letter.is_ascii_digit()
        })
        .unwrap_or(length);
    &directive[start..]
}

fn starts_with_in_either_case(text: &[u8], word: &[u8]) -> bool {
    text.len() >= word.len() && text[..word.len()].eq_ignore_ascii_case(word)
}
