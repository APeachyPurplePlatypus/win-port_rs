//! Where each ship in transit is drawn on the Europe screen's sea lane.
//!
//! The first ships are drawn full size; later ones go in rows of smaller and smaller
//! pictures.

/// Where one ship in transit is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TransitLocation {
    /// Which row of pictures the ship is in, 0 for the full-size ones.
    pub tier: i16,
    pub x: i16,
    /// The first picture of the tier's size; the original sets none for the last tier.
    pub sprite: Option<i16>,
    pub width: i16,
    pub size: i16,
}

const FULL_SIZE_SHIP_COUNT: i16 = 4;
const HALF_SIZE_SHIP_COUNT: i16 = 8;
const FULL_SIZE: i16 = 32;

const FULL_SIZE_SPRITE: i16 = 0x146;
const HALF_SIZE_SPRITE: i16 = 0x134;
const QUARTER_SIZE_SPRITE: i16 = 0x12a;

/// A ship's row and its place in that row.
struct TierPlace {
    tier: i16,
    place: i16,
}

fn tier_place(ship_number: i16, quarter_size_ship_count: i16) -> TierPlace {
    if ship_number < FULL_SIZE_SHIP_COUNT {
        return TierPlace {
            tier: 0,
            place: ship_number,
        };
    }
    let number_past_full_size = ship_number - FULL_SIZE_SHIP_COUNT;
    if number_past_full_size < HALF_SIZE_SHIP_COUNT {
        return TierPlace {
            tier: 1,
            place: number_past_full_size,
        };
    }
    let number_past_half_size = number_past_full_size - HALF_SIZE_SHIP_COUNT;
    if number_past_half_size < quarter_size_ship_count {
        return TierPlace {
            tier: 2,
            place: number_past_half_size,
        };
    }
    TierPlace { tier: 3, place: 0 }
}

/// The original's `get_transit_loc`: where the ship numbered `ship_number` among those in
/// transit is drawn, given where the lane starts, how many quarter-size ships fit, and the
/// extra gap between full-size ships. The original hands the five results back through
/// pointers; here they come back together.
pub fn get_transit_loc(
    ship_number: i16,
    lane_x: i16,
    quarter_size_ship_count: i16,
    full_size_gap: i16,
) -> TransitLocation {
    let TierPlace { tier, place } = tier_place(ship_number, quarter_size_ship_count);
    let size = FULL_SIZE >> tier;
    let spacing = match tier {
        0 => size.wrapping_add(full_size_gap),
        2 => size + 1,
        _ => size,
    };
    let x = place.wrapping_mul(spacing).wrapping_add(lane_x);
    match tier {
        0 => TransitLocation {
            tier,
            x,
            sprite: Some(FULL_SIZE_SPRITE),
            width: size,
            size,
        },
        1 => TransitLocation {
            tier,
            x: x.wrapping_add(2),
            sprite: Some(HALF_SIZE_SPRITE),
            width: size - 2,
            size,
        },
        2 => TransitLocation {
            tier,
            x: x.wrapping_add(1),
            sprite: Some(QUARTER_SIZE_SPRITE),
            width: size - 1,
            size,
        },
        _ => TransitLocation {
            tier,
            x,
            sprite: None,
            width: size,
            size,
        },
    }
}
