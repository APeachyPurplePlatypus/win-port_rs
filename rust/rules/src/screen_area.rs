//! Areas of the screen.

/// The original's `InBox`: whether a point is inside an area given by its corner, width and
/// height. The corner's own column and row are outside it. The far edges are worked out in
/// 16 bits.
pub fn in_box(x: i16, y: i16, left: i16, top: i16, width: i16, height: i16) -> bool {
    x > left && y > top && left.wrapping_add(width) > x && top.wrapping_add(height) > y
}

/// A place on the screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Point {
    pub x: i16,
    pub y: i16,
}

/// An area of the screen by its edges, which are inside it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rect {
    pub left: i16,
    pub top: i16,
    pub right: i16,
    pub bottom: i16,
}

impl Rect {
    fn width(&self) -> i16 {
        self.right.wrapping_sub(self.left)
    }

    fn height(&self) -> i16 {
        self.bottom.wrapping_sub(self.top)
    }

    /// Whether the area holds no point, as the system's rectangle routines judge it.
    pub fn is_empty(&self) -> bool {
        self.left >= self.right || self.top >= self.bottom
    }

    /// The smallest area holding both areas, as the system's `UnionRect` makes it: an empty
    /// area is left out, and two give an area of nothing at the origin.
    pub fn united_with(&self, other: &Rect) -> Rect {
        match (self.is_empty(), other.is_empty()) {
            (true, true) => Rect::default(),
            (true, false) => *other,
            (false, true) => *self,
            (false, false) => Rect {
                left: self.left.min(other.left),
                top: self.top.min(other.top),
                right: self.right.max(other.right),
                bottom: self.bottom.max(other.bottom),
            },
        }
    }

    /// The area moved `across` and `down`, as the system's `OffsetRect` moves it.
    pub fn offset_by(&self, across: i16, down: i16) -> Rect {
        Rect {
            left: self.left.wrapping_add(across),
            top: self.top.wrapping_add(down),
            right: self.right.wrapping_add(across),
            bottom: self.bottom.wrapping_add(down),
        }
    }

    /// The area grown by `reach` on every side, as the system's `InflateRect` grows it.
    pub fn grown_by(&self, reach: i16) -> Rect {
        Rect {
            left: self.left.wrapping_sub(reach),
            top: self.top.wrapping_sub(reach),
            right: self.right.wrapping_add(reach),
            bottom: self.bottom.wrapping_add(reach),
        }
    }
}

/// The original's `InRect`: whether a point is inside an area, its edges included.
pub fn in_rect(area: &Rect, x: i16, y: i16) -> bool {
    (area.left..=area.right).contains(&x) && (area.top..=area.bottom).contains(&y)
}

/// The original's `rect_width_1008_d5cf`: how far an area's right edge is from its left.
pub fn rect_width_1008_d5cf(area: &Rect) -> i16 {
    area.width()
}

/// The original's `rect_width_1010_2ea8`: how far an area's right edge is from its left.
pub fn rect_width_1010_2ea8(area: &Rect) -> i16 {
    area.width()
}

/// The original's `rect_width_1010_ed6c`: how far an area's right edge is from its left.
pub fn rect_width_1010_ed6c(area: &Rect) -> i16 {
    area.width()
}

/// The original's `rect_width_1020_b01f`: how far an area's right edge is from its left.
pub fn rect_width_1020_b01f(area: &Rect) -> i16 {
    area.width()
}

/// The original's `rect_width_1030_e4e5`: how far an area's right edge is from its left.
pub fn rect_width_1030_e4e5(area: &Rect) -> i16 {
    area.width()
}

/// The original's `rect_width_1038_8967`: how far an area's right edge is from its left.
pub fn rect_width_1038_8967(area: &Rect) -> i16 {
    area.width()
}

/// The original's `rect_width_1038_dfbd`: how far an area's right edge is from its left.
pub fn rect_width_1038_dfbd(area: &Rect) -> i16 {
    area.width()
}

/// The original's `rect_width_1040_44e8`: how far an area's right edge is from its left.
pub fn rect_width_1040_44e8(area: &Rect) -> i16 {
    area.width()
}

/// The original's `rect_width_1040_a903`: how far an area's right edge is from its left.
pub fn rect_width_1040_a903(area: &Rect) -> i16 {
    area.width()
}

/// The original's `rect_width_1048_d69b`: how far an area's right edge is from its left.
pub fn rect_width_1048_d69b(area: &Rect) -> i16 {
    area.width()
}

/// The original's `rect_width_1048_daca`: how far an area's right edge is from its left.
pub fn rect_width_1048_daca(area: &Rect) -> i16 {
    area.width()
}

/// The original's `rect_width_1050_830c`: how far an area's right edge is from its left.
pub fn rect_width_1050_830c(area: &Rect) -> i16 {
    area.width()
}

/// The original's `rect_width_1058_bd2d`: how far an area's right edge is from its left.
pub fn rect_width_1058_bd2d(area: &Rect) -> i16 {
    area.width()
}

/// The original's `rect_width_1060_63b5`: how far an area's right edge is from its left.
pub fn rect_width_1060_63b5(area: &Rect) -> i16 {
    area.width()
}

/// The original's `rect_width_1060_8865`: how far an area's right edge is from its left.
pub fn rect_width_1060_8865(area: &Rect) -> i16 {
    area.width()
}

/// The original's `rect_width_1060_ae90`: how far an area's right edge is from its left.
pub fn rect_width_1060_ae90(area: &Rect) -> i16 {
    area.width()
}

/// The original's `rect_width_1068_d79c`: how far an area's right edge is from its left.
pub fn rect_width_1068_d79c(area: &Rect) -> i16 {
    area.width()
}

/// The original's `rect_height_1008_d5ee`: how far an area's bottom edge is from its top.
pub fn rect_height_1008_d5ee(area: &Rect) -> i16 {
    area.height()
}

/// The original's `rect_height_1010_2ec7`: how far an area's bottom edge is from its top.
pub fn rect_height_1010_2ec7(area: &Rect) -> i16 {
    area.height()
}

/// The original's `rect_height_1010_ed8b`: how far an area's bottom edge is from its top.
pub fn rect_height_1010_ed8b(area: &Rect) -> i16 {
    area.height()
}

/// The original's `rect_height_1020_b03e`: how far an area's bottom edge is from its top.
pub fn rect_height_1020_b03e(area: &Rect) -> i16 {
    area.height()
}

/// The original's `rect_height_1030_e9b2`: how far an area's bottom edge is from its top.
pub fn rect_height_1030_e9b2(area: &Rect) -> i16 {
    area.height()
}

/// The original's `rect_height_1038_8986`: how far an area's bottom edge is from its top.
pub fn rect_height_1038_8986(area: &Rect) -> i16 {
    area.height()
}

/// The original's `rect_height_1038_dfdc`: how far an area's bottom edge is from its top.
pub fn rect_height_1038_dfdc(area: &Rect) -> i16 {
    area.height()
}

/// The original's `rect_height_1040_aa80`: how far an area's bottom edge is from its top.
pub fn rect_height_1040_aa80(area: &Rect) -> i16 {
    area.height()
}

/// The original's `rect_height_1048_d6ba`: how far an area's bottom edge is from its top.
pub fn rect_height_1048_d6ba(area: &Rect) -> i16 {
    area.height()
}

/// The original's `rect_height_1048_dae9`: how far an area's bottom edge is from its top.
pub fn rect_height_1048_dae9(area: &Rect) -> i16 {
    area.height()
}

/// The original's `rect_height_1050_832b`: how far an area's bottom edge is from its top.
pub fn rect_height_1050_832b(area: &Rect) -> i16 {
    area.height()
}

/// The original's `rect_height_1058_bd4c`: how far an area's bottom edge is from its top.
pub fn rect_height_1058_bd4c(area: &Rect) -> i16 {
    area.height()
}

/// The original's `rect_height_1068_d7bb`: how far an area's bottom edge is from its top.
pub fn rect_height_1068_d7bb(area: &Rect) -> i16 {
    area.height()
}

/// The original's `rect_height_1060_63d4`: how far an area's bottom edge is from its top.
pub fn rect_height_1060_63d4(area: &Rect) -> i16 {
    area.height()
}

/// The original's `rect_height_1060_8b0b`: how far an area's bottom edge is from its top.
pub fn rect_height_1060_8b0b(area: &Rect) -> i16 {
    area.height()
}

/// The original's `rect_height_1060_aeaf`: how far an area's bottom edge is from its top.
pub fn rect_height_1060_aeaf(area: &Rect) -> i16 {
    area.height()
}

/// The original's `rect_width_1010_2b62`: how far the right edge is from the left in the
/// bounds that a picture, or whatever else the original is handed, starts with.
pub fn rect_width_1010_2b62(bounds: &Rect) -> i16 {
    bounds.width()
}

/// The original's `rect_width_1020_ace9`: how far the right edge is from the left in the
/// bounds that a picture, or whatever else the original is handed, starts with.
pub fn rect_width_1020_ace9(bounds: &Rect) -> i16 {
    bounds.width()
}

/// The original's `rect_width_1038_87fa`: how far the right edge is from the left in the
/// bounds that a picture, or whatever else the original is handed, starts with.
pub fn rect_width_1038_87fa(bounds: &Rect) -> i16 {
    bounds.width()
}

/// The original's `rect_width_1050_841c`: how far the right edge is from the left in the
/// bounds that a picture, or whatever else the original is handed, starts with.
pub fn rect_width_1050_841c(bounds: &Rect) -> i16 {
    bounds.width()
}

/// The original's `rect_width_1060_88e7`: how far the right edge is from the left in the
/// bounds that a picture, or whatever else the original is handed, starts with.
pub fn rect_width_1060_88e7(bounds: &Rect) -> i16 {
    bounds.width()
}

/// The original's `rect_height_1010_2b81`: how far the bottom edge is from the top in the
/// bounds that a picture, or whatever else the original is handed, starts with.
pub fn rect_height_1010_2b81(bounds: &Rect) -> i16 {
    bounds.height()
}

/// The original's `rect_height_1020_ad08`: how far the bottom edge is from the top in the
/// bounds that a picture, or whatever else the original is handed, starts with.
pub fn rect_height_1020_ad08(bounds: &Rect) -> i16 {
    bounds.height()
}

/// The original's `rect_height_1050_83da`: how far the bottom edge is from the top in the
/// bounds that a picture, or whatever else the original is handed, starts with.
pub fn rect_height_1050_83da(bounds: &Rect) -> i16 {
    bounds.height()
}

/// The original's `rect_height_1060_8906`: how far the bottom edge is from the top in the
/// bounds that a picture, or whatever else the original is handed, starts with.
pub fn rect_height_1060_8906(bounds: &Rect) -> i16 {
    bounds.height()
}

/// The original's `rect_is_empty`: whether an area's far edges are at or before its near
/// ones, either way. The distances are worked out in 16 bits.
pub fn rect_is_empty(area: &Rect) -> bool {
    area.width() <= 0 || area.height() <= 0
}

/// A place on a screen and its size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScreenBox {
    pub x: i16,
    pub y: i16,
    pub width: i16,
    pub height: i16,
}

const CARGO_BOX_SPACING: i16 = 24;
const CARGO_BOX_WIDTH: i16 = 10;
const CARGO_BOX_HEIGHT: i16 = 12;

fn cargo_box(hold: i16, first_x: i16, y: i16) -> ScreenBox {
    ScreenBox {
        x: hold.wrapping_mul(CARGO_BOX_SPACING).wrapping_add(first_x),
        y,
        width: CARGO_BOX_WIDTH,
        height: CARGO_BOX_HEIGHT,
    }
}

/// The original's `compute_colony_cargo_box`: where on the colony screen one of the holds
/// of the ship in port is drawn.
pub fn compute_colony_cargo_box(hold: i16) -> ScreenBox {
    const FIRST_X: i16 = 0xfa;
    const Y: i16 = 0x161;

    cargo_box(hold, FIRST_X, Y)
}

/// The original's `compute_europe_cargo_box`: where on the Europe screen one of the holds
/// of the ship at the docks is drawn.
pub fn compute_europe_cargo_box(hold: i16) -> ScreenBox {
    const FIRST_X: i16 = 0x122;
    const Y: i16 = 0x171;

    cargo_box(hold, FIRST_X, Y)
}

/// The original's `inShipyard`: whether a point of the Europe screen is inside the part
/// where the ships in port lie, edges excluded.
pub fn in_shipyard(x: i16, y: i16) -> bool {
    const SHIPYARD: Edges = Edges {
        left: 0x11c,
        right: 0x1bf,
        top: 0x102,
        bottom: 0x192,
    };

    SHIPYARD.surround(x, y)
}

/// The four edges of a part of a screen. A point on an edge is outside the part.
struct Edges {
    left: i16,
    right: i16,
    top: i16,
    bottom: i16,
}

impl Edges {
    fn surround(&self, x: i16, y: i16) -> bool {
        x > self.left && x < self.right && y > self.top && y < self.bottom
    }
}

/// The original's `inUnitsBox`: whether a point of the Europe screen is inside the part that
/// shows the units waiting on the docks, edges excluded.
pub fn in_units_box(x: i16, y: i16) -> bool {
    const UNITS_BOX: Edges = Edges {
        left: 0x1bf,
        right: 0x280,
        top: 0x102,
        bottom: 0x195,
    };

    UNITS_BOX.surround(x, y)
}

/// The original's `inCargoBox`: whether a point of the Europe screen is inside the part that
/// shows the holds of the ship at the docks, edges excluded.
pub fn in_cargo_box(x: i16, y: i16) -> bool {
    const CARGO_BOX: Edges = Edges {
        left: 0x122,
        right: 0x1b0,
        top: 0x16e,
        bottom: 0x190,
    };

    CARGO_BOX.surround(x, y)
}

/// The original's `inMarketBox`: whether a point of the Europe screen is inside the part that
/// shows the market along the bottom, edges excluded.
pub fn in_market_box(x: i16, y: i16) -> bool {
    const MARKET_BOX: Edges = Edges {
        left: 0x0,
        right: 0x262,
        top: 0x198,
        bottom: 0x1c9,
    };

    MARKET_BOX.surround(x, y)
}

/// The original's `inInboundBox`: whether a point of the Europe screen is inside the part that
/// shows the ships sailing to Europe, edges excluded.
pub fn in_inbound_box(x: i16, y: i16) -> bool {
    const INBOUND_BOX: Edges = Edges {
        left: 0x8f,
        right: 0x11a,
        top: 0x102,
        bottom: 0x17b,
    };

    INBOUND_BOX.surround(x, y)
}

/// The original's `inOutboundBox`: whether a point of the Europe screen is inside the part that
/// shows the ships sailing to the New World, edges excluded.
pub fn in_outbound_box(x: i16, y: i16) -> bool {
    const OUTBOUND_BOX: Edges = Edges {
        left: 0x2,
        right: 0x8d,
        top: 0x102,
        bottom: 0x17b,
    };

    OUTBOUND_BOX.surround(x, y)
}

/// What `europe_mouse_area` answers for each part of the Europe screen.
pub mod europe_area {
    pub const MARKET: i16 = 0;
    pub const SHIPS_IN_PORT: i16 = 1;
    pub const INBOUND_SHIPS: i16 = 2;
    pub const OUTBOUND_SHIPS: i16 = 3;
    pub const UNITS_ON_THE_DOCKS: i16 = 4;
    pub const HOLDS: i16 = 10;
    pub const NOWHERE: i16 = 15;
}

/// The original's `EuropeMouseArea`: which part of the Europe screen a point is in. The
/// holds count only inside the part where the ships in port lie, and the units on the
/// docks only outside it.
pub fn europe_mouse_area(x: i16, y: i16) -> i16 {
    if in_market_box(x, y) {
        return europe_area::MARKET;
    }
    if in_inbound_box(x, y) {
        return europe_area::INBOUND_SHIPS;
    }
    if in_outbound_box(x, y) {
        return europe_area::OUTBOUND_SHIPS;
    }
    if in_shipyard(x, y) {
        return if in_cargo_box(x, y) {
            europe_area::HOLDS
        } else {
            europe_area::SHIPS_IN_PORT
        };
    }
    if in_units_box(x, y) {
        return europe_area::UNITS_ON_THE_DOCKS;
    }
    europe_area::NOWHERE
}

/// The original's `europe_area_hit_region`: meant to say which of seven parts of the
/// Europe screen the pointer is in, but it asks a routine that answers nothing about each.
/// Nothing in the game calls it.
pub fn europe_area_hit_region() -> i16 {
    // BUG(1995) B82: each part is tested by an empty routine's answer, taken as nought.
    europe_area::NOWHERE
}

/// What `colony_mouse_area` answers for each part of the colony screen.
pub mod colony_area {
    pub const COLONISTS: i16 = 0;
    pub const MAP: i16 = 1;
    pub const BUILDINGS: i16 = 2;
    pub const UNITS_OUTSIDE: i16 = 4;
    pub const MARKET: i16 = 5;
    pub const HOLDS: i16 = 7;
    pub const SHIPS_IN_PORT: i16 = 8;
    pub const NOWHERE: i16 = 0x14;
}

const COLONY_BUILDINGS: Edges = Edges {
    left: 0,
    right: 0x190,
    top: 0,
    bottom: 0x109,
};
const COLONY_MARKET: Edges = Edges {
    left: 0,
    right: 0x262,
    top: 0x186,
    bottom: 0x1b8,
};
const COLONY_UNITS_OUTSIDE: Edges = Edges {
    left: 0x19e,
    right: 0x258,
    top: 0x110,
    bottom: 0x183,
};
const COLONY_MAP: Edges = Edges {
    left: 0x1a8,
    right: 0x268,
    top: 0x24,
    bottom: 0xe4,
};
const COLONY_COLONISTS: Edges = Edges {
    left: 0,
    right: 0xf0,
    top: 0x110,
    bottom: 0x183,
};
const COLONY_PORT: Edges = Edges {
    left: 0xf2,
    right: 0x19c,
    top: 0x110,
    bottom: 0x184,
};
const COLONY_HOLDS: Edges = Edges {
    left: 0xfa,
    right: 0x194,
    top: 0x161,
    bottom: 0x184,
};

/// The original's `ColonyMouseArea`: which part of the colony screen a point is in. The
/// holds lie inside the part where the ships in port are; no other parts overlap.
pub fn colony_mouse_area(x: i16, y: i16) -> i16 {
    const PARTS_IN_ORDER: [(Edges, i16); 5] = [
        (COLONY_BUILDINGS, colony_area::BUILDINGS),
        (COLONY_MARKET, colony_area::MARKET),
        (COLONY_UNITS_OUTSIDE, colony_area::UNITS_OUTSIDE),
        (COLONY_MAP, colony_area::MAP),
        (COLONY_COLONISTS, colony_area::COLONISTS),
    ];

    for (part, area) in PARTS_IN_ORDER {
        if part.surround(x, y) {
            return area;
        }
    }
    if !COLONY_PORT.surround(x, y) {
        return colony_area::NOWHERE;
    }
    if COLONY_HOLDS.surround(x, y) {
        colony_area::HOLDS
    } else {
        colony_area::SHIPS_IN_PORT
    }
}
