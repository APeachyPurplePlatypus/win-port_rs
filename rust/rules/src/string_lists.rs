//! Strings the game keeps in numbered lists among its resources: each list a count, high
//! byte first, then its strings one after another, each its length and then its letters.

use crate::game::Game;
use std::ops::RangeInclusive;

use crate::far_pointer::FarPointer;
use crate::host::Resources;
use crate::system_resources::{
    mslock_resource_1040_a99c, msunlock_resource_1040_a9bc, ResourceKind, ResourceRef,
};
use crate::text_edit::pascal_to_c;

const STRING_LIST_KIND: ResourceKind = ResourceKind(*b"STRN");
/// How many bytes the game's buffer for a loaded string has: a length and as many letters
/// as a byte counts.
pub const LOADED_STRING_BYTES: usize = 256;
const NO_STRING: u8 = 0;
const COUNT_BYTES: usize = 2;

/// The original's `load_string_resource`: copies string `index`, counted from one, of the
/// list numbered `list` into `string`, its length first. Where there is no such list, or
/// the list has fewer strings, the length is nought.
///
/// Panics where the original reads past the list's bytes, as it does for string nought,
/// which it takes as string 65,536; where the list cannot be held in place; and where the
/// string does not fit `string`.
pub fn load_string_resource(
    resources: &mut impl Resources,
    string: &mut [u8],
    list: i16,
    index: i16,
) {
    if index < 0 {
        string[0] = NO_STRING;
        return;
    }
    let resource = resources.resource(&STRING_LIST_KIND, list);
    if resource == ResourceRef::NONE {
        string[0] = NO_STRING;
        return;
    }
    let list_bytes = held_list(resources, resource);
    let count = i16::from_be_bytes([list_byte(&list_bytes, 0), list_byte(&list_bytes, 1)]);
    if count < index {
        msunlock_resource_1040_a9bc(resources, resource);
        resources.release_resource(resource);
        string[0] = NO_STRING;
        return;
    }
    let start = place_of_string(&list_bytes, index);
    let length = usize::from(list_byte(&list_bytes, start));
    assert!(
        length < string.len(),
        "load_string_resource would copy {length} letters after the length into {} bytes",
        string.len()
    );
    string[..=length].copy_from_slice(list_part(&list_bytes, start..=start + length));
    resources.unlock_resource(resource);
    resources.release_resource(resource);
}

/// The original's `load_string`: loads string `index`, counted from nought, of the list
/// numbered `list` into the game's buffer for a loaded string, ended by a zero byte, and
/// gives it.
pub fn load_string<'a>(
    game: &'a mut Game,
    resources: &mut impl Resources,
    list: i16,
    index: i16,
) -> &'a [u8] {
    game.loaded_string[0] = NO_STRING;
    load_string_resource(
        resources,
        &mut game.loaded_string,
        list,
        index.wrapping_add(1),
    );
    pascal_to_c(&mut game.loaded_string);
    &game.loaded_string
}

/// The bytes of a list, which the system holds in place while they are read.
fn held_list(resources: &mut impl Resources, resource: ResourceRef) -> Vec<u8> {
    let place = mslock_resource_1040_a99c(resources, resource);
    assert!(
        place != FarPointer::NONE,
        "load_string_resource reads a list of strings the system could not hold in place"
    );
    let mut bytes = vec![0; resources.resource_size(resource) as usize];
    resources.copy_resource_bytes(place, &mut bytes);
    bytes
}

/// Where string `index` starts, found by stepping over the strings before it. The count of
/// strings to step over is 16 bits, so string nought steps over 65,535.
fn place_of_string(list_bytes: &[u8], index: i16) -> usize {
    let mut place = COUNT_BYTES;
    let mut strings_before = index.wrapping_sub(1);
    while strings_before != 0 {
        place += 1 + usize::from(list_byte(list_bytes, place));
        strings_before = strings_before.wrapping_sub(1);
    }
    place
}

fn list_byte(list_bytes: &[u8], place: usize) -> u8 {
    list_part(list_bytes, place..=place)[0]
}

fn list_part(list_bytes: &[u8], places: RangeInclusive<usize>) -> &[u8] {
    let last = *places.end();
    list_bytes.get(places).unwrap_or_else(|| {
        panic!(
            "load_string_resource reads byte {last} of a list of strings that holds {}",
            list_bytes.len()
        )
    })
}
