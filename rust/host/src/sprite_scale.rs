//! The size the drawing library draws pictures at: a fraction kept for all pictures, and the
//! map from each place of a drawn picture to the place of the picture it shows.

use colonization_rules::host::TickClock;

/// How many places a scale map holds: the widest and tallest a drawn picture may be.
pub const SCALE_MAP_ENTRIES: usize = 0x400;
/// How many scales the library keeps maps for at once.
const KEPT_SCALES: usize = 16;

/// A scale and its map, and when it was last asked for.
#[derive(Clone, Copy, Debug)]
pub struct ScaleSlot {
    pub stamp: i32,
    pub numerator: i16,
    pub denominator: i16,
    pub map: [i16; SCALE_MAP_ENTRIES],
}

impl ScaleSlot {
    const UNUSED: ScaleSlot = ScaleSlot {
        stamp: 0,
        numerator: 0,
        denominator: 0,
        map: [0; SCALE_MAP_ENTRIES],
    };
}

/// The scale pictures are drawn at, and the maps of the scales asked for lately.
#[derive(Clone, Debug)]
pub struct SpriteScale {
    pub numerator: i16,
    pub denominator: i16,
    pub slots: [ScaleSlot; KEPT_SCALES],
    /// The slot whose map is drawn with; none before a scale is first set.
    pub current: Option<usize>,
}

impl Default for SpriteScale {
    fn default() -> Self {
        SpriteScale {
            numerator: 0,
            denominator: 0,
            slots: [ScaleSlot::UNUSED; KEPT_SCALES],
            current: None,
        }
    }
}

impl SpriteScale {
    /// The map drawn with now.
    pub fn map(&self, routine: &str) -> &[i16; SCALE_MAP_ENTRIES] {
        let slot = self
            .current
            .unwrap_or_else(|| panic!("`{routine}` draws before any scale is set"));
        &self.slots[slot].map
    }

    fn is_shrinking(&self) -> bool {
        self.numerator < self.denominator
    }
}

/// The original's `scale_cache_reset`: forgets every scale kept, and draws at full size.
pub fn scale_cache_reset(scale: &mut SpriteScale, clock: &mut impl TickClock) {
    for slot in &mut scale.slots {
        slot.stamp = 0;
        slot.numerator = 0;
        slot.denominator = 0;
    }
    set_global_sprite_scale(scale, clock, 1, 1);
}

/// The original's `GetGlobalSpriteScale`: the scale pictures are drawn at, as a numerator
/// and a denominator.
pub fn get_global_sprite_scale(scale: &SpriteScale) -> (i16, i16) {
    (scale.numerator, scale.denominator)
}

/// The original's `SetGlobalSpriteScale`: draws pictures from now on at `numerator` parts
/// in `denominator`, each at least 1, with the kept map of that scale, or else with a new
/// map made in place of the one asked for longest ago.
pub fn set_global_sprite_scale(
    scale: &mut SpriteScale,
    clock: &mut impl TickClock,
    numerator: i16,
    denominator: i16,
) {
    scale.numerator = numerator.max(1);
    scale.denominator = denominator.max(1);
    let mut oldest = clock.ticks();
    let mut longest_unused = None;
    for (place, slot) in scale.slots.iter_mut().enumerate() {
        if slot.numerator == scale.numerator && slot.denominator == scale.denominator {
            slot.stamp = clock.ticks();
            scale.current = Some(place);
            return;
        }
        if slot.stamp <= oldest {
            oldest = slot.stamp;
            longest_unused = Some(place);
        }
    }
    let place = longest_unused.unwrap_or_else(|| {
        panic!("`SetGlobalSpriteScale` finds every kept scale asked for after now")
    });
    let slot = &mut scale.slots[place];
    slot.numerator = scale.numerator;
    slot.denominator = scale.denominator;
    slot.stamp = clock.ticks();
    fill_scale_map(&mut slot.map, scale.numerator, scale.denominator);
    scale.current = Some(place);
}

/// Each place of a drawn picture shows the place of the picture a running sum has reached:
/// the sum gains the numerator for each place of the picture and loses the denominator for
/// each place drawn. Arithmetic is the original's, in 16 bits.
fn fill_scale_map(map: &mut [i16; SCALE_MAP_ENTRIES], numerator: i16, denominator: i16) {
    let (mut sum, draw_while_at_least) = if numerator >= denominator {
        (numerator, denominator)
    } else {
        (0, 0)
    };
    let mut picture_place: i16 = 0;
    let mut drawn_place = 0;
    while drawn_place < SCALE_MAP_ENTRIES {
        while sum >= draw_while_at_least && drawn_place < SCALE_MAP_ENTRIES {
            map[drawn_place] = picture_place;
            drawn_place += 1;
            sum = sum.wrapping_sub(denominator);
        }
        sum = sum.wrapping_add(numerator);
        picture_place = picture_place.wrapping_add(1);
    }
}

/// The original's `ScaleMult`: how many places of a drawn picture `amount` places of the
/// picture take, from the drawn place `start` on. Where pictures are drawn smaller, an
/// amount that ends between drawn places is cut short unless `exact` is not nought.
pub fn scale_mult(scale: &SpriteScale, amount: i16, start: i16, exact: i16) -> i16 {
    const ROUTINE: &str = "ScaleMult";
    if amount == 0 {
        return 0;
    }
    let map = scale.map(ROUTINE);
    let entry = |place: i16| -> i16 {
        *map.get(place as u16 as usize).unwrap_or_else(|| {
            panic!("`{ROUTINE}` reads place {place} of a scale map of {SCALE_MAP_ENTRIES}")
        })
    };
    let limit = entry(start).wrapping_add(amount.wrapping_abs());
    let mut place = start;
    while entry(place) < limit {
        place = place.wrapping_add(1);
    }
    if scale.is_shrinking() && exact == 0 && entry(place) != limit {
        place = place.wrapping_sub(1);
    }
    let places = place.wrapping_sub(start);
    if amount < 0 {
        places.wrapping_neg()
    } else {
        places
    }
}
