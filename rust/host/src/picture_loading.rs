//! Loading one of the game's pictures into a drawing port: its size, its colours and its
//! pixels, from a picture resource.

use colonization_rules::drawing::Port;
use colonization_rules::far_pointer::FarPointer;
use colonization_rules::random::RandomGenerator;
use colonization_rules::screen_area::Rect;

use crate::color_tables::{ctable_fill, grport_color_sync};
use crate::library_fields::{byte_swap_1068_97f1, error_code_set};
use crate::memory::moved_by;
use crate::picture_decoding::mspic_decompress;
use crate::resources::ResourceSystem;
use crate::sprite_loading::{
    msget_resource_1068_94c7, mslock_resource_1068_94f8, msrelease_resource_1068_9549,
    report_error_1068_94ea,
};
use crate::surfaces::{msgraf_orient, wing_dib_flip, DrawingSystem};

const ROUTINE: &str = "GRPort_LoadPicture";
/// The kind of the game's picture resources.
const PICTURE_KIND: &[u8; 4] = b"CvPc";
/// The drawing library's error for a picture the game's resources do not have.
const PICTURE_NOT_FOUND_ERROR: i16 = 3;
/// A picture's header: its width and height, each with its high byte first, the size of
/// its codes, and how many colours it has less one. Its colours follow, three bytes each,
/// then its codes.
const WIDTH_AT: i32 = 0;
const HEIGHT_AT: i32 = 2;
const CODE_SIZE_AT: i32 = 4;
const LAST_COLOUR_AT: i32 = 5;
const COLOURS_AT: i32 = 6;
const COLOUR_BYTES: i32 = 3;
/// What the routine gives. The original gives nothing on purpose where it loads the
/// picture, so whatever its last call left; no caller reads it.
const LOADED_OR_NOT: i16 = 0;

/// The original's `GRPort_LoadPicture`: makes a port anew at the size of the game's picture
/// `picture`, through the port's own way to resize (`resize_port`), unpacks the picture's
/// pixels into it, puts `colour_count` of the picture's colours from `first_colour` on into
/// the colour table at `colours`, and has the port take the table's colours.
#[allow(clippy::too_many_arguments)]
pub fn grport_load_picture(
    system: &mut DrawingSystem,
    resources: &ResourceSystem,
    random: &mut RandomGenerator,
    port: &mut Port,
    resize_port: impl FnOnce(&mut DrawingSystem, &mut Port, &Rect) -> i16,
    picture: i16,
    first_colour: i16,
    colour_count: i16,
    colours: FarPointer,
) -> i16 {
    let resource = msget_resource_1068_94c7(resources, &mut system.memory, PICTURE_KIND, picture);
    if resource == FarPointer::NONE {
        report_error_1068_94ea();
        error_code_set(system, PICTURE_NOT_FOUND_ERROR);
        return LOADED_OR_NOT;
    }
    let header = mslock_resource_1068_94f8(resource);
    let width = read_size(system, header, WIDTH_AT);
    let height = read_size(system, header, HEIGHT_AT);
    let area = Rect {
        left: 0,
        top: 0,
        right: width,
        bottom: height,
    };
    if resize_port(system, port, &area) == 0 {
        msrelease_resource_1068_9549(&mut system.memory, resource);
        return LOADED_OR_NOT;
    }
    let picture_colours = i32::from(read_byte(system, header, LAST_COLOUR_AT)) + 1;
    if colours != FarPointer::NONE {
        let first_picture_colour = moved_by(header, COLOURS_AT);
        ctable_fill(
            system,
            random,
            colours,
            first_colour,
            colour_count,
            first_picture_colour,
        );
    }
    let codes = moved_by(header, picture_colours * COLOUR_BYTES + COLOURS_AT);
    let code_size = i16::from(read_byte(system, header, CODE_SIZE_AT));
    mspic_decompress(
        &mut system.memory,
        codes,
        first_colour as u8,
        code_size,
        port.row_bytes,
        width,
        height,
        port.pixels,
    );
    grport_color_sync(system, port, colours);
    if msgraf_orient(system, port.window) == 0 {
        wing_dib_flip(system, port.window);
    }
    msrelease_resource_1068_9549(&mut system.memory, resource);
    LOADED_OR_NOT
}

fn read_byte(system: &DrawingSystem, header: FarPointer, offset: i32) -> u8 {
    system.memory.byte_at(moved_by(header, offset), ROUTINE)
}

/// A width or a height of the header, stored with its high byte first.
fn read_size(system: &DrawingSystem, header: FarPointer, offset: i32) -> i16 {
    let stored = u16::from_le_bytes([
        read_byte(system, header, offset),
        read_byte(system, header, offset + 1),
    ]);
    byte_swap_1068_97f1(stored) as i16
}
