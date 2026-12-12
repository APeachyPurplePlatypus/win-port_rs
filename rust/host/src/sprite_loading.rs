//! Loading a picture from the game's resources into memory of its own, and holding its
//! memory in place while it is drawn.

use colonization_rules::drawing::Sprite;
use colonization_rules::far_pointer::FarPointer;
use colonization_rules::screen_area::{Point, Rect};

use crate::library_fields::{rect_height_1068_96c8, swap_word_identity_1068_9518};
use crate::memory::{
    moved_by, msallocate_handle, mscopy_mem, msdispose_handle, mshlock, mshunlock, Memory,
};
use crate::resources::{
    msget_resource, mslock_resource, msrelease_resource, msunlock_resource, ResourceSystem,
};

/// The kind of the game's picture resources.
const PICTURE_KIND: &[u8; 4] = b"SPRT";
/// Where the parts of a picture's resource are, before its rows.
const HOT_SPOT_X_PLACE: usize = 0;
const HOT_SPOT_Y_PLACE: usize = 2;
const BOUNDS_PLACE: usize = 4;
const AREA_PLACE: usize = 12;
const KEY_PLACE: usize = 20;
const ROWS_SIZE_PLACE: usize = 21;
const ROWS_PLACE: i32 = 25;
/// The bytes of a row's header before its pixels: where it starts, and how many it has.
const ROW_HEADER_BYTES: i32 = 4;
const PIXEL_COUNT_PLACE: usize = 2;

/// The original's `Sprite_Init`: loads the picture numbered `number` from the game's
/// resources into `sprite`, in memory of its own, and holds that memory. A picture no
/// resource has is reported, and the sprite is left as it was.
pub fn sprite_init(
    resources: &ResourceSystem,
    memory: &mut Memory,
    sprite: &mut Sprite,
    number: i16,
) {
    const ROUTINE: &str = "Sprite_Init";
    let resource = msget_resource_1068_94c7(resources, memory, PICTURE_KIND, number);
    if resource == FarPointer::NONE {
        report_error_1068_94ea();
        return;
    }
    let place = mslock_resource_1068_94f8(resource);
    let header = Header {
        bytes: memory.bytes(place, ROUTINE),
        routine: ROUTINE,
    };
    sprite.hot_spot = Point {
        x: swap_word_identity_1068_9518(header.word(HOT_SPOT_X_PLACE)),
        y: swap_word_identity_1068_9518(header.word(HOT_SPOT_Y_PLACE)),
    };
    copy_rect(&header.rect(BOUNDS_PLACE), &mut sprite.bounds);
    copy_rect(&header.rect(AREA_PLACE), &mut sprite.area);
    sprite.key = header.byte(KEY_PLACE);
    let rows_size = identity_ptr_1068_9991(header.long(ROWS_SIZE_PLACE));

    if sprite.pixels != FarPointer::NONE {
        sprite_unlock(sprite);
    }
    if sprite.handle != 0 {
        sprite.handle = msdispose_handle(memory, sprite.handle as u16) as i16;
    }
    sprite.handle = msallocate_handle(memory, rows_size as u32) as i16;
    let rows = mshlock(memory, sprite.handle as u16);
    let rows_in_resource = moved_by(place, ROWS_PLACE);
    mscopy_mem(memory, rows_in_resource, rows, rows_size);
    swap_sprite_row_words(memory, rows, rect_height_1068_96c8(&sprite.area));
    mshunlock(sprite.handle as u16);
    msunlock_resource_1068_952d(resource);
    msrelease_resource_1068_9549(memory, resource);
    sprite_lock(memory, sprite);
}

/// The original's `Sprite_Lock`: holds a picture's memory in place, where it is not held.
pub fn sprite_lock(memory: &Memory, sprite: &mut Sprite) {
    if sprite.pixels == FarPointer::NONE {
        sprite.pixels = mshlock(memory, sprite.handle as u16);
    }
}

/// The original's `Sprite_Unlock`: lets a picture's memory move again, where it is held.
pub fn sprite_unlock(sprite: &mut Sprite) {
    if sprite.pixels != FarPointer::NONE {
        sprite.pixels = mshunlock(sprite.handle as u16);
    }
}

/// The original's `swap_sprite_row_words`: reads the two words of each of a picture's first
/// `row_count` rows as the game reads them, which on Windows leaves them as they are.
pub fn swap_sprite_row_words(memory: &mut Memory, rows: FarPointer, row_count: i16) {
    const ROUTINE: &str = "swap_sprite_row_words";
    let mut row = rows;
    for _ in 0..row_count.max(0) {
        let bytes = memory.bytes_mut(row, ROUTINE);
        for place in [0, 2] {
            let word = Header {
                bytes,
                routine: ROUTINE,
            }
            .word(place);
            bytes[place..place + 2]
                .copy_from_slice(&swap_word_identity_1068_9518(word).to_le_bytes());
        }
        row = skip_record(memory, row);
    }
}

/// The original's `skip_record`: where the row after a picture's row starts: past its
/// header and its pixels.
pub fn skip_record(memory: &Memory, row: FarPointer) -> FarPointer {
    const ROUTINE: &str = "skip_record";
    let pixel_count = Header {
        bytes: memory.bytes(row, ROUTINE),
        routine: ROUTINE,
    }
    .word(PIXEL_COUNT_PLACE);
    moved_by(row, i32::from(pixel_count) + ROW_HEADER_BYTES)
}

/// The original's `copy_rect`: copies an area.
pub fn copy_rect(from: &Rect, onto: &mut Rect) {
    *onto = *from;
}

/// The original's `identity_ptr_1068_9991`: the 32-bit number it is given, unchanged.
pub fn identity_ptr_1068_9991(long: i32) -> i32 {
    long
}

/// The original's `report_error_1068_94ea`: an empty routine; the errors reported through
/// it go nowhere.
pub fn report_error_1068_94ea() {}

/// The original's `MSGetResource_1068_94c7`: the drawing library's way to `MSGetResource`.
pub fn msget_resource_1068_94c7(
    resources: &ResourceSystem,
    memory: &mut Memory,
    kind: &[u8; 4],
    number: i16,
) -> FarPointer {
    msget_resource(resources, memory, kind, number)
}

/// The original's `MSLockResource_1068_94f8`: the drawing library's way to `MSLockResource`.
pub fn mslock_resource_1068_94f8(resource: FarPointer) -> FarPointer {
    mslock_resource(resource)
}

/// The original's `MSUnlockResource_1068_952d`: the drawing library's way to
/// `MSUnlockResource`.
pub fn msunlock_resource_1068_952d(resource: FarPointer) {
    msunlock_resource(resource);
}

/// The original's `MSReleaseResource_1068_9549`: the drawing library's way to
/// `MSReleaseResource`.
pub fn msrelease_resource_1068_9549(memory: &mut Memory, resource: FarPointer) {
    msrelease_resource(memory, resource);
}

/// Bytes a routine reads numbers from, failing with the routine's name past their end.
struct Header<'a> {
    bytes: &'a [u8],
    routine: &'a str,
}

impl Header<'_> {
    fn array<const COUNT: usize>(&self, place: usize) -> [u8; COUNT] {
        self.bytes
            .get(place..place + COUNT)
            .and_then(|bytes| bytes.try_into().ok())
            .unwrap_or_else(|| {
                panic!(
                    "`{}` reads {COUNT} bytes at {place} of {} bytes",
                    self.routine,
                    self.bytes.len()
                )
            })
    }

    fn byte(&self, place: usize) -> u8 {
        self.array::<1>(place)[0]
    }

    fn word(&self, place: usize) -> i16 {
        i16::from_le_bytes(self.array(place))
    }

    fn long(&self, place: usize) -> i32 {
        i32::from_le_bytes(self.array(place))
    }

    fn rect(&self, place: usize) -> Rect {
        Rect {
            left: self.word(place),
            top: self.word(place + 2),
            right: self.word(place + 4),
            bottom: self.word(place + 6),
        }
    }
}
