//! Copying a text the game keeps among its resources, found by its name, into the game's
//! own bytes.

use crate::far_pointer::FarPointer;
use crate::host::Resources;
use crate::system_resources::ResourceRef;
use crate::text_reader::{name_to_look_up, TEXT_KIND};

const ROUTINE: &str = "copy_text_resource";
const NOT_FOUND: i16 = 0;
const COPIED: i16 = 1;
const TERMINATOR: u8 = 0;

/// The original's `copy_text_resource`: copies the first `count` bytes of the text named
/// `name` into `into`, as far as the text's zero byte and noughts after it, and gives
/// whether there is such a text. The count is unsigned.
///
/// Panics for a name of 32 letters or more, a count past the end of `into`, a text that
/// has no zero byte within its bytes before the count, and a text the system cannot hold
/// in place: in each the original reads or writes past the end of its bytes.
pub fn copy_text_resource(
    resources: &mut impl Resources,
    name: &[u8],
    into: &mut [u8],
    count: i16,
) -> i16 {
    let mut name_as_looked_up = name_to_look_up(name, ROUTINE);
    let resource = resources.named_resource(&TEXT_KIND, &mut name_as_looked_up);
    if resource == ResourceRef::NONE {
        return NOT_FOUND;
    }
    let text = held_text(resources, resource);
    copy_up_to_the_terminator(&text, into, usize::from(count as u16));
    resources.unlock_resource(resource);
    resources.release_resource(resource);
    COPIED
}

fn held_text(resources: &mut impl Resources, resource: ResourceRef) -> Vec<u8> {
    let place = resources.lock_resource(resource);
    assert!(
        place != FarPointer::NONE,
        "{ROUTINE} reads a text the system could not hold in place"
    );
    let mut text = vec![0; resources.resource_size(resource) as usize];
    resources.copy_resource_bytes(place, &mut text);
    text
}

/// Copies `count` bytes as the C library's `strncpy` does: the text's bytes up to its zero
/// byte, then noughts.
fn copy_up_to_the_terminator(text: &[u8], into: &mut [u8], count: usize) {
    assert!(
        count <= into.len(),
        "{ROUTINE} would copy {count} bytes into {}",
        into.len()
    );
    let length = (0..count)
        .find(|place| text_byte(text, *place) == TERMINATOR)
        .unwrap_or(count);
    into[..length].copy_from_slice(&text[..length]);
    into[length..count].fill(TERMINATOR);
}

fn text_byte(text: &[u8], place: usize) -> u8 {
    *text.get(place).unwrap_or_else(|| {
        panic!(
            "{ROUTINE} reads byte {place} of a text that holds {}",
            text.len()
        )
    })
}
