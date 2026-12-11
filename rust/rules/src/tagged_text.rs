//! Pages of formatted text kept in a file of text, each under a line that tags it.

use crate::drawing::Port;
use crate::fancy_text::draw_wrapped_text;
use crate::files::{
    disk_file_dtor, file_msopen_file_1040_a922, msclose_file_1040_a956, msseek_file_1040_a877,
    DiskFile,
};
use crate::game::Game;
use crate::host::{Drawing, FileSystem, WindowSystem};
use crate::line_reading::{read_text_line_1040_a89b, read_text_paragraph};
use crate::placeholders::report_error_1040_a948;
use crate::screen_area::Rect;
use crate::text::terminated_text;

const ROUTINE: &str = "DoFancyText";
const LINE_BYTES: usize = 0x226;
const LONGEST_LINE_READ: i16 = 0xff;
const START_OF_THE_FILE: i32 = 0;
/// What a line that tags the page after it starts with.
const TAG_MARK: u8 = b'@';
const COULD_NOT_OPEN: &[u8] = b"Could not open file in DoFancyText -";

/// The original's `DoFancyText`: opens the file of text `name` and writes into `area` the
/// page that follows its line `@tag`, laid out as [`draw_wrapped_text`] lays it out. A
/// file that does not open is reported to the error log; one without the tag writes
/// nothing. The file is closed again as the routine's file object is let go of.
pub fn do_fancy_text(
    game: &Game,
    host: &mut (impl Drawing + FileSystem + WindowSystem),
    port: &Port,
    name: &[u8],
    tag: &[u8],
    area: &Rect,
) {
    let mut file = DiskFile::default();
    if file_msopen_file_1040_a922(host, &mut file, name) == 0 {
        report_error_1040_a948(COULD_NOT_OPEN, name);
        disk_file_dtor(host, &mut file);
        return;
    }
    msseek_file_1040_a877(host, &file, START_OF_THE_FILE);
    let mut line = [0u8; LINE_BYTES];
    while read_text_line_1040_a89b(host, &file, &mut line, LONGEST_LINE_READ) != 0 {
        if is_the_tag_line(&line, tag) {
            read_text_paragraph(host, &file, &mut line);
            draw_wrapped_text(game, host, port, area, terminated_text(&line, 0, ROUTINE));
            break;
        }
    }
    msclose_file_1040_a956(host, &mut file);
    disk_file_dtor(host, &mut file);
}

fn is_the_tag_line(line: &[u8], tag: &[u8]) -> bool {
    line[0] == TAG_MARK && terminated_text(line, 1, ROUTINE) == tag
}
