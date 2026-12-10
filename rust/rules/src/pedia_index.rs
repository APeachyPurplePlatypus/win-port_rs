//! Drawing a page of the encyclopedia's index: two columns of eight entry names.

use crate::drawing::Port;
use crate::game::Game;
use crate::host::Drawing;
use crate::named_lines::pedia_win_pedia_name;
use crate::pedia_entries::{PediaEntries, PediaEntryRef};
use crate::screen_area::{rect_height_1060_63d4, rect_width_1060_63b5, Rect};
use crate::vlist::{vlist_head_1060_68db, vlist_next_1060_68fb};
use crate::window_object::ChildWindow;

const ROWS_PER_PAGE: i16 = 8;
const ENTRIES_PER_PAGE: i16 = 2 * ROWS_PER_PAGE;
const NAME_COLOR: u8 = 0xff;
const LEFT_ALIGNED: i16 = 0;
/// What the window's frame keeps clear of names, across and down.
const FRAME_MARGIN_ACROSS: i16 = 0x55;
const FRAME_MARGIN_DOWN: i16 = 0x50;
const COLUMN_INDENT: i16 = 0x1e;
const FIRST_ROW_DOWN: i16 = 0x28;

/// The original's `PediaWin_FillListArea`: writes the names of the entries on the index's
/// current page, sixteen to a page, row by row across two columns, in white in the heading
/// font. The place of each name is worked out from the window's frame.
pub fn pedia_win_fill_list_area(
    game: &mut Game,
    drawing: &mut impl Drawing,
    port: &Port,
    frame: &ChildWindow,
    entries: &mut PediaEntries,
) {
    let mut entry = first_entry_of_page(entries);
    let mut row = 0;
    while row < ROWS_PER_PAGE {
        let Some(left_entry) = entry else { return };
        drawing.set_text_color(NAME_COLOR);
        let down = row_down(&frame.rect, row);
        draw_name(
            game,
            drawing,
            port,
            entries,
            left_entry,
            left_column_across(&frame.rect),
            down,
        );
        entry = vlist_next_1060_68fb(&mut entries.list);
        if let Some(right_entry) = entry {
            let across = right_column_across(&frame.rect);
            draw_name(game, drawing, port, entries, right_entry, across, down);
            entry = vlist_next_1060_68fb(&mut entries.list);
        }
        row += 1;
    }
}

fn first_entry_of_page(entries: &mut PediaEntries) -> Option<PediaEntryRef> {
    let mut entry = vlist_head_1060_68db(&mut entries.list);
    let entries_before = entries
        .page
        .wrapping_mul(ENTRIES_PER_PAGE)
        .wrapping_sub(ENTRIES_PER_PAGE);
    for _ in 0..entries_before {
        entry = vlist_next_1060_68fb(&mut entries.list);
    }
    entry
}

fn draw_name(
    game: &mut Game,
    drawing: &mut impl Drawing,
    port: &Port,
    entries: &PediaEntries,
    entry: PediaEntryRef,
    across: i16,
    down: i16,
) {
    let name = pedia_win_pedia_name(game, entries.entry(entry)).to_vec();
    drawing.draw_text(port, &game.fonts.heading, &name, across, down, LEFT_ALIGNED);
}

fn usable_width(frame: &Rect) -> i16 {
    rect_width_1060_63b5(frame).wrapping_sub(FRAME_MARGIN_ACROSS)
}

fn row_height(frame: &Rect) -> i16 {
    rect_height_1060_63d4(frame).wrapping_sub(FRAME_MARGIN_DOWN) / ROWS_PER_PAGE
}

fn left_column_across(frame: &Rect) -> i16 {
    (usable_width(frame) / 2 / 2)
        .wrapping_add(frame.left)
        .wrapping_add(COLUMN_INDENT)
}

fn right_column_across(frame: &Rect) -> i16 {
    (usable_width(frame) / 2)
        .wrapping_add(frame.left)
        .wrapping_add(usable_width(frame) / 2 / 2)
        .wrapping_add(COLUMN_INDENT)
}

fn row_down(frame: &Rect, row: i16) -> i16 {
    row_height(frame)
        .wrapping_mul(row)
        .wrapping_add(frame.top)
        .wrapping_add(row_height(frame) / 2)
        .wrapping_add(FIRST_ROW_DOWN)
}
