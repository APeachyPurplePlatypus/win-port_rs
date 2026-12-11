//! Text laid out word by word into an area, wrapped at its right edge, with marks in it
//! that break a line, indent and colour a word.

use crate::control_look::wrap_font;
use crate::drawing::{font_height_1040_a8c4, Font, Port};
use crate::far_pointer::FarPointer;
use crate::game::Game;
use crate::host::{Drawing, Resources, WindowSystem};
use crate::screen_area::{rect_width_1040_a903, Rect};
use crate::system_resources::{
    mslock_resource_1040_a99c, msrelease_resource_1040_a9d8, msunlock_resource_1040_a9bc,
    resource_find_1040_a976, ResourceRef,
};
use crate::text_reader::{name_to_look_up, TEXT_KIND};
use crate::window_system::msget_text_length_1040_a8dd;

const ROUTINE: &str = "ParseFancyTextAndShow";

const LINE_BREAK: u8 = b'^';
const INDENT: u8 = 0xf9;
const HIGHLIGHT_FROM_HERE: u8 = b'{';
const HIGHLIGHT_ENDS_WITH_THIS_WORD: u8 = b'}';
const SPACE: u8 = b' ';
const END_OF_TEXT: u8 = 0;
/// An indent widens the word by five spaces but the line by four.
const WORD_INDENT: &[u8] = b"     ";
const LINE_INDENT: &[u8] = b"    ";
const TEXT_COLOR: u8 = 0xfa;
const HIGHLIGHT_COLOR: u8 = 0xc;
const GAP_BETWEEN_LINES: i16 = 2;
const WORD_ALIGNMENT: i16 = 1;
/// The bytes the original keeps a line and a word in, the nought that ends each among them.
const LINE_ROOM: usize = 0x100;
const WORD_ROOM: usize = 0x50;

/// The original's `ParseFancyTextAndShow`: lays `text` out word by word in the font
/// wrapped text is measured in, from the top left of `area`, and writes each word if
/// `should_draw`; gives how far down the line after the last is. A word that takes the
/// line past the area's width starts the next line, `^` breaks a line, a byte 0xf9
/// indents, and `{` colours the text from there on until the word that `}` ends, which
/// `}` also ends as a space does.
///
/// Panics where the text's line or word outgrows the room the original keeps it in, and
/// for a font that is none of the game's.
pub fn parse_fancy_text_and_show(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    area: &Rect,
    text: &[u8],
    should_draw: bool,
) -> i16 {
    let font = wrap_font(game, ROUTINE);
    let line_step = font_height_1040_a8c4(&font).wrapping_add(GAP_BETWEEN_LINES);
    let writer = Writer {
        port,
        font,
        should_draw,
    };
    let mut x = area.left;
    let mut y = (font_height_1040_a8c4(&font) / 2).wrapping_add(area.top);
    host.set_text_color(TEXT_COLOR);
    let mut line = Vec::new();
    let mut word = Vec::new();
    let mut line_width = 0;
    let mut is_highlighted = false;
    let mut rest = text;
    let mut is_done = false;
    while !is_done {
        let mut letter = match rest.split_first() {
            Some((&letter, after)) if letter != END_OF_TEXT => {
                rest = after;
                letter
            }
            _ => {
                is_done = true;
                LINE_BREAK
            }
        };
        match letter {
            LINE_BREAK => {
                writer.write(host, &word, x, y);
                y = y.wrapping_add(line_step);
                x = area.left;
                line.clear();
                word.clear();
                if let Some((&SPACE, after)) = rest.split_first() {
                    rest = after;
                }
            }
            INDENT => {
                add_to(&mut word, WORD_INDENT, WORD_ROOM);
                add_to(&mut line, LINE_INDENT, LINE_ROOM);
            }
            HIGHLIGHT_FROM_HERE => host.set_text_color(HIGHLIGHT_COLOR),
            HIGHLIGHT_ENDS_WITH_THIS_WORD => {
                is_highlighted = true;
                letter = SPACE;
            }
            _ => {
                add_to(&mut line, &[letter], LINE_ROOM);
                line_width = msget_text_length_1040_a8dd(host, &font, &line);
                add_to(&mut word, &[letter], WORD_ROOM);
            }
        }
        if rect_width_1040_a903(area) < line_width {
            y = y.wrapping_add(line_step);
            x = area.left;
            line.clone_from(&word);
            line_width = msget_text_length_1040_a8dd(host, &font, &line);
        }
        if letter == SPACE {
            writer.write(host, &word, x, y);
            x = x.wrapping_add(msget_text_length_1040_a8dd(host, &font, &word));
            word.clear();
            if is_highlighted {
                host.set_text_color(TEXT_COLOR);
                is_highlighted = false;
            }
        }
    }
    y
}

struct Writer<'a> {
    port: &'a Port,
    font: Font,
    should_draw: bool,
}

impl Writer<'_> {
    fn write(&self, host: &mut impl Drawing, word: &[u8], x: i16, y: i16) {
        if self.should_draw {
            host.draw_text(self.port, &self.font, word, x, y, WORD_ALIGNMENT);
        }
    }
}

/// Adds `more` to the end of `text`, which the original keeps, with the nought that ends
/// it, in `room` bytes.
fn add_to(text: &mut Vec<u8>, more: &[u8], room: usize) {
    let length = text.len() + more.len();
    assert!(
        length < room,
        "{ROUTINE} needs {} bytes for a line or word it keeps in {room}",
        length + 1
    );
    text.extend_from_slice(more);
}

/// The original's `draw_wrapped_text`: writes `text` into `area` as
/// [`parse_fancy_text_and_show`] lays it out, and does not say how far down it ends.
pub fn draw_wrapped_text(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    port: &Port,
    area: &Rect,
    text: &[u8],
) {
    parse_fancy_text_and_show(game, host, port, area, text, true);
}

/// The original's `draw_text_resource`: writes the text the game's resources hold under
/// `name` into `area` as [`draw_wrapped_text`] does, where the system can hold the text in
/// place. The text ends at its first zero byte.
///
/// Panics for a name that does not fit the 32 bytes the original copies it into, and for a
/// text with no zero byte among its resource's bytes, which the original reads past.
pub fn draw_text_resource(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem + Resources),
    port: &Port,
    name: &[u8],
    area: &Rect,
) {
    let mut name_as_looked_up = name_to_look_up(name, "draw_text_resource");
    let resource = resource_find_1040_a976(host, &TEXT_KIND, &mut name_as_looked_up);
    let place = mslock_resource_1040_a99c(host, resource);
    if place != FarPointer::NONE {
        let text = text_held_at(host, resource, place);
        draw_wrapped_text(game, host, port, area, &text);
    }
    msunlock_resource_1040_a9bc(host, resource);
    msrelease_resource_1040_a9d8(host, resource);
}

/// The bytes of a text resource held in place, which hold the zero byte its text ends at.
fn text_held_at(
    resources: &mut impl Resources,
    resource: ResourceRef,
    place: FarPointer,
) -> Vec<u8> {
    let mut bytes = vec![0; resources.resource_size(resource) as usize];
    resources.copy_resource_bytes(place, &mut bytes);
    assert!(
        bytes.contains(&END_OF_TEXT),
        "draw_text_resource reads a text past the {} bytes of its resource",
        bytes.len()
    );
    bytes
}
