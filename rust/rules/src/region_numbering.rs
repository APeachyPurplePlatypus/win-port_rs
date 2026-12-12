//! Numbering the bodies of water and of land of a new map, so that the game can tell which
//! squares are of one ocean or one continent.

use crate::arithmetic::{max_int_1038_e46c, min_int_1038_e446};
use crate::control_chain::Controls;
use crate::game::Game;
use crate::map::on_map;
use crate::map_planes::terrain_is_ocean;
use crate::opening_pages::{build_check, OpeningHost};
use crate::plane_buffer::buffer_fill;

const ROUTINE: &str = "map_find_continents";
/// What the map's steps give [`build_check`]: the player cannot send the pages away.
const PAGES_GO_ON: i16 = 0;
/// The routine counts the squares of this many regions while it numbers them.
const REGION_COUNTS: usize = 0x2000;
/// The game keeps numbers up to this one for the regions of each element; the last stands
/// for every region past the others too.
const LAST_REGION: i16 = 0xf;
const NO_REGION: i16 = 0;
/// The land of the map's first and last rows is numbered from past the regions kept, so
/// that each pole is a region of its own.
const FIRST_POLE_REGION_SEARCH: i16 = 0x10;

/// The two kinds of region, numbered in this order.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Element {
    Water,
    Land,
}

impl Element {
    /// The bit of [`map_find_continents`]'s answer that says the element ran out of numbers.
    fn ran_out_bit(self) -> i16 {
        match self {
            Element::Water => 2,
            Element::Land => 1,
        }
    }

    fn is_of_element(self, game: &Game, x: i16, y: i16) -> bool {
        on_map(game.map_size, x, y) && terrain_is_ocean(game, x, y) == (self == Element::Water)
    }
}

/// The original's `map_find_continents`: numbers the map's bodies of water, then of land,
/// in the continent plane, and keeps the size of each of the first sixteen regions of land.
/// Gives a bit for each element whose regions ran out of numbers: 2 for water, 1 for land.
/// The site plane is left holding the land's numbers.
pub fn map_find_continents(
    game: &mut Game,
    host: &mut impl OpeningHost,
    controls: &Controls,
) -> i16 {
    let mut ran_out: i16 = 0;
    let mut sizes = vec![0u16; REGION_COUNTS];
    buffer_fill(&mut game.map.continents, 0);
    for element in [Element::Water, Element::Land] {
        sizes.fill(0);
        buffer_fill(&mut game.map.sites, 0);
        label_the_regions(game, host, controls, element, &mut sizes);
        if !renumber_the_regions(game, host, controls, &mut sizes) {
            ran_out |= element.ran_out_bit();
        }
    }
    for (kept_size, size) in game.regions.sizes.iter_mut().zip(&sizes) {
        *kept_size = *size as i16;
    }
    ran_out
}

/// The squares of the element, row by row from the top and each row from the east, each in
/// the region of a square above it, or else of the square before it, or else in a new one.
/// Where two regions meet they become the lower of the two. The square before is the last
/// one looked at, so the first square of a row follows on from the last of the row above.
fn label_the_regions(
    game: &mut Game,
    host: &mut impl OpeningHost,
    controls: &Controls,
    element: Element,
    sizes: &mut [u16],
) {
    let size = game.map_size;
    let mut region = NO_REGION;
    let mut y: i16 = 1;
    while size.height.wrapping_sub(1) > y {
        for x in (1..=size.width.wrapping_sub(2)).rev() {
            if !element.is_of_element(game, x, y) {
                region = NO_REGION;
                continue;
            }
            for column_step in -1..=1 {
                let above = i16::from(site_at(game, x + column_step, y - 1));
                if above == NO_REGION {
                    continue;
                }
                region = if region != NO_REGION && region != above {
                    join_two_regions(game, sizes, above, region, y)
                } else {
                    above
                };
            }
            if region == NO_REGION {
                let is_pole = y == 1 || size.height.wrapping_sub(2) == y;
                let search_from = if is_pole && element == Element::Land {
                    FIRST_POLE_REGION_SEARCH
                } else {
                    NO_REGION
                };
                region = first_unused_region(sizes, search_from);
            }
            *site_at_mut(game, x, y) = region as u8;
            let count = &mut sizes[region as usize];
            *count = count.wrapping_add(1);
        }
        build_check(game, host, controls, PAGES_GO_ON);
        y += 1;
    }
}

/// Makes every square of the higher region of two, in the rows labelled so far, one of the
/// lower, and gives the lower.
fn join_two_regions(game: &mut Game, sizes: &mut [u16], first: i16, second: i16, y: i16) -> i16 {
    let lower = min_int_1038_e446(first, second);
    let higher = max_int_1038_e46c(first, second);
    // BUG(1995) B14: the lower region's count is doubled; the higher's is lost.
    sizes[lower as usize] = sizes[lower as usize].wrapping_add(sizes[lower as usize]);
    sizes[higher as usize] = 0;
    let width = game.map_size.width;
    for row in 1..=y {
        for column in 1..=width {
            let site = site_at_mut(game, column, row);
            if *site == higher as u8 {
                *site = lower as u8;
            }
        }
    }
    lower
}

/// The first region after `search_from` with no squares counted.
fn first_unused_region(sizes: &[u16], search_from: i16) -> i16 {
    let mut region = search_from;
    loop {
        region += 1;
        let count = sizes.get(region as usize).unwrap_or_else(|| {
            panic!("{ROUTINE} reads the count of region {region} from {REGION_COUNTS} counts")
        });
        if *count == 0 {
            return region;
        }
    }
}

/// Gives the regions numbered past the kept ones the next numbers free, in the order the
/// map meets them, and copies every region into the continent plane. Gives whether the
/// numbers lasted.
fn renumber_the_regions(
    game: &mut Game,
    host: &mut impl OpeningHost,
    controls: &Controls,
    sizes: &mut [u16],
) -> bool {
    let size = game.map_size;
    let mut did_numbers_last = true;
    let mut position: i16 = 0;
    for _ in 0..size.height {
        for _ in 0..size.width {
            let region = i16::from(plane_byte(&game.map.sites, position));
            if region != NO_REGION {
                if region > LAST_REGION {
                    let renumbered = renumber_a_square(sizes, region);
                    did_numbers_last &= renumbered.is_some();
                    let kept_region = renumbered.unwrap_or(LAST_REGION);
                    *plane_byte_mut(&mut game.map.sites, position) = kept_region as u8;
                }
                let site = plane_byte(&game.map.sites, position);
                *plane_byte_mut(&mut game.map.continents, position) = site;
            }
            position = position.wrapping_add(1);
        }
        build_check(game, host, controls, PAGES_GO_ON);
    }
    did_numbers_last
}

/// The number a square of a region past the kept ones takes, or none where the numbers
/// have run out. A region with no squares counted gives no region.
fn renumber_a_square(sizes: &mut [u16], region: i16) -> Option<i16> {
    let count = sizes[region as usize];
    if count == 0 {
        return Some(NO_REGION);
    }
    // BUG(1995) B93: the region's count is left holding its new number as a negative, for
    // its later squares to find, but the counts are unsigned and the test for a negative
    // one finds none: each later square takes another number, while the numbers last.
    let new_region = first_unused_region(sizes, NO_REGION);
    if new_region > LAST_REGION {
        return None;
    }
    sizes[new_region as usize] = count;
    sizes[region as usize] = new_region.wrapping_neg() as u16;
    Some(new_region)
}

fn site_at(game: &Game, x: i16, y: i16) -> u8 {
    plane_byte(&game.map.sites, square_position(game, x, y))
}

fn site_at_mut(game: &mut Game, x: i16, y: i16) -> &mut u8 {
    let position = square_position(game, x, y);
    plane_byte_mut(&mut game.map.sites, position)
}

/// Where a square's byte is in a plane, the column not checked against the map's width.
fn square_position(game: &Game, x: i16, y: i16) -> i16 {
    y.wrapping_mul(game.map_size.width).wrapping_add(x)
}

fn plane_byte(plane: &[u8], position: i16) -> u8 {
    *usize::try_from(position)
        .ok()
        .and_then(|index| plane.get(index))
        .unwrap_or_else(|| {
            panic!(
                "{ROUTINE} reads byte {position} of a map plane of {}",
                plane.len()
            )
        })
}

fn plane_byte_mut(plane: &mut [u8], position: i16) -> &mut u8 {
    let plane_bytes = plane.len();
    usize::try_from(position)
        .ok()
        .and_then(|index| plane.get_mut(index))
        .unwrap_or_else(|| {
            panic!("{ROUTINE} writes byte {position} of a map plane of {plane_bytes}")
        })
}
