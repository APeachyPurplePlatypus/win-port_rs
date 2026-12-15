//! The crown's expeditionary force coming ashore beside one of the rebels' colonies in the
//! War of Independence, one wave a turn.

use crate::allied_landing::{LandingHost, LandingWindows};
use crate::arithmetic::{max_int_1038_86a6, max_ptr_1038_8d92, min_int_1038_8680, sort_16x16};
use crate::army::type_of_army;
use crate::colony::NAME_OFFSET;
use crate::colony_facts::colony_rebel;
use crate::colony_strength::get_strength;
use crate::control_chain::Controls;
use crate::crown_seizures::purge_square;
use crate::current::set_colony;
use crate::directions::DIRECTION_COUNT;
use crate::game::{Game, FORCE_KINDS};
use crate::host::TickClock;
use crate::map_icon_slide::map_win_slide_icon;
use crate::map_planes::{continent_at, is_city, land_region_at, owner_of, terrain_is_ocean};
use crate::map_redraw::{draw_map_region, set_center};
use crate::map_searches::top_unit_in_square;
use crate::message_arguments::set_name_slot_1038_8775;
use crate::music::force_mood;
use crate::sighting::spot_unit;
use crate::stack::stack_check;
use crate::stack_order::relocate_stacked_units;
use crate::stack_placing::Square;
use crate::text::terminated_text;
use crate::text_dialogs::popm;
use crate::unit::{Unit, UnitKind};
use crate::unit_chain::next_unit;
use crate::unit_creation::create_unit;
use crate::unit_table::unit_before_the_table;
use crate::unit_turn::end_unit_turn;
use crate::unit_type::{unit_type_byte, ATTACK_OFFSET, HOLDS_OFFSET};

const ROUTINE: &str = "king_invasion";

const REGULARS: usize = 0;
const CAVALRY: usize = 1;
const MEN_O_WAR: usize = 2;
const ARTILLERY: usize = 3;

/// A force this small, or one of ships alone, is disbanded once it can land no more.
const SMALLEST_FORCE_KEPT: i16 = 5;

/// Only colonies whose status has this bit are invaded, and only the first ten of them.
const INVASION_COLONY_FLAG: u8 = 0x40;
const MOST_COLONIES_WEIGHED: usize = 10;
const FULL_SUPPORT_PERCENT: i16 = 100;
const TOLERANCE_WEIGHT_ADDED: i16 = 25;
/// The tally `stack_check` keeps of the defenders on a square.
const DEFENDERS_TALLY: i16 = 10;
const WEIGHT_OF_A_DEFENDER: i16 = 75;
const MOST_PASSES: i16 = 3;
/// Passes from this one on take the colony tried as it is.
const LAST_PASS_THAT_SKIPS: i16 = 2;
const STRENGTH_PER_MOUNTED_OR_ARTILLERY: u32 = 3;
const MOST_MOUNTED_OR_ARTILLERY_WITH_REGULARS: i16 = 2;
const REGULARS_THAT_CUT_THE_CAP: i16 = 2;

/// The region of the map's water a ship may anchor in: the open sea.
const OPEN_SEA: u8 = 1;
/// A square holding another power's man-of-war scores this, whatever land is free.
const SCORE_BESIDE_A_RIVAL_MAN_O_WAR: i16 = 1;

const TROOPS_MADE_OFF_THE_MAP: Square = Square { x: -2, y: -2 };
const LEAST_TROOPS_LANDED: i16 = 3;
/// More defenders than any square holds, so the first square measured is the fewest so far.
const MORE_DEFENDERS_THAN_ANY: i16 = 99;
/// The tally `stack_check` keeps of the units able to fight on a square.
const FIGHTERS_TALLY: i16 = 2;
const SLIDE_FLAGS: i16 = 0xc0;
/// The squares around the colony drawn afresh as each soldier comes ashore, on each side.
const SQUARES_AROUND_REDRAWN: i16 = 2;
const SIDE_REDRAWN: i16 = 2 * SQUARES_AROUND_REDRAWN + 1;
const CURSOR_LEFT_IN_PLACE: bool = false;

const MOOD_OF_WAR: i16 = 3;
const COLONY_SLOT: i16 = 0;
const INVASION_TEXT: &[u8] = b"INVASION";
const INVASION_FIGURE: i16 = 1;

/// The original's `king_invasion`: one wave of the crown's force against `nation`, the
/// rebels. With no man-of-war left, one is granted when the crown has none at sea, and
/// nothing lands. Otherwise the target is picked among the first ten of the rebels' colonies
/// whose status has bit 0x40, by tolerance and size less the defenders there, starting from
/// the best and passing over those the force cannot take. A man-of-war anchors in the square
/// of open sea beside it with the most free land of its region around, and up to a ship-load
/// of troops comes ashore onto the land around both: onto the crown's squares first, with a
/// few cavalry and artillery, and failing those against the fewest defenders. A force of
/// five or fewer, or of ships alone, that lands nothing this turn is disbanded.
pub fn king_invasion(
    game: &mut Game,
    host: &mut impl LandingHost,
    clock: &mut dyn TickClock,
    controls: &mut Controls,
    windows: &mut LandingWindows,
    nation: i16,
) {
    let forces = game.header.royal_forces();
    if forces[MEN_O_WAR] == 0 {
        grant_a_man_o_war_when_none_is_at_sea(game);
        return;
    }
    let total = forces.into_iter().fold(0i16, i16::wrapping_add);
    let is_spent_unless_it_lands =
        total < SMALLEST_FORCE_KEPT || total.wrapping_sub(forces[MEN_O_WAR]) == 0;
    let has_landed =
        forces[MEN_O_WAR] != total && land_a_wave(game, host, clock, controls, windows, nation);
    if is_spent_unless_it_lands && !has_landed {
        game.header.set_royal_forces([0; FORCE_KINDS]);
    }
}

fn grant_a_man_o_war_when_none_is_at_sea(game: &mut Game) {
    let crown = game.header.mother_country();
    let tallies = usize::try_from(crown)
        .ok()
        .and_then(|power| game.standings.unit_tallies.get(power))
        .unwrap_or_else(|| panic!("{ROUTINE}: no units are tallied for power {crown}"));
    if tallies[usize::from(UnitKind::MAN_O_WAR.0)] != 0 {
        return;
    }
    let mut forces = game.header.royal_forces();
    forces[MEN_O_WAR] = forces[MEN_O_WAR].wrapping_add(1);
    game.header.set_royal_forces(forces);
}

/// The colony the wave is aimed at, and how many troops it brings.
struct Target {
    strength: i16,
    troops: i16,
}

/// Picks the colony, anchors a man-of-war beside it and brings the troops ashore. False when
/// no colony can be taken, no square anchored in, or no ship made; the current colony is
/// then the last tried.
fn land_a_wave(
    game: &mut Game,
    host: &mut impl LandingHost,
    clock: &mut dyn TickClock,
    controls: &mut Controls,
    windows: &mut LandingWindows,
    nation: i16,
) -> bool {
    let Some(target) = choose_target(game, host, controls, windows, nation) else {
        return false;
    };
    let colony = current_colony_square(game);
    let region = land_region_at(game, colony.x, colony.y);
    let Some(anchorage) = choose_anchorage(game, host, controls, windows, colony, region) else {
        return false;
    };
    if !anchor_the_ship(game, host, clock, controls, windows, anchorage, nation) {
        return false;
    }
    announce_the_invasion(game, host, controls, windows);
    land_the_troops(
        game, host, clock, controls, windows, target, anchorage, region, nation,
    );
    true
}

/// The colony to invade, made current: the strongest by weight first, passing over in up
/// to three passes those the force cannot take, then the last tried as it is; and the
/// troops the wave brings there. None when no colony is weighed, or every one is passed
/// over.
fn choose_target(
    game: &mut Game,
    host: &mut impl LandingHost,
    controls: &mut Controls,
    windows: &mut LandingWindows,
    nation: i16,
) -> Option<Target> {
    let mut colonies = [0i16; MOST_COLONIES_WEIGHED];
    let mut weights = [0i16; MOST_COLONIES_WEIGHED];
    let (count, last_unit_seen) = weigh_the_colonies(
        game,
        host,
        controls,
        windows,
        nation,
        &mut colonies,
        &mut weights,
    );
    if count == 0 {
        return None;
    }
    sort_16x16(count as i16, &mut colonies, &mut weights);
    let defences = defences_left(
        game,
        host,
        controls,
        windows,
        &colonies[..count],
        last_unit_seen,
    );

    let mut troops = 0;
    let mut strength = 0;
    let mut skipped = 0;
    let mut has_skipped = true;
    let mut pass = 0;
    while has_skipped && pass < MOST_PASSES {
        skipped = 0;
        while skipped < count && has_skipped {
            has_skipped = false;
            let tried = count - 1 - skipped;
            set_colony(game, colonies[tried]);
            strength = defences[tried];
            troops = max_int_1038_86a6(1, strength);
            let (cavalry, artillery) = mounted_and_artillery_for(game, troops);
            if pass != 0 {
                troops = min_int_1038_8680(ship_holds(game), troops);
            }
            let regulars = game.header.royal_forces()[REGULARS];
            let force_to_hand = regulars.wrapping_add(cavalry).wrapping_add(artillery);
            if pass < LAST_PASS_THAT_SKIPS && force_to_hand < troops {
                skipped += 1;
                has_skipped = true;
            }
        }
        pass += 1;
    }
    if skipped >= count {
        return None;
    }
    Some(Target {
        strength,
        troops: min_int_1038_8680(ship_holds(game), troops),
    })
}

/// How many cavalry and how many artillery the force has to hand against a colony needing
/// `troops`: up to one for each eight, at least one, and only one each while the regulars
/// are as many as both.
fn mounted_and_artillery_for(game: &Game, troops: i16) -> (i16, i16) {
    let forces = game.header.royal_forces();
    let mut cap = mounted_or_artillery_cap(troops);
    if forces[REGULARS] >= forces[CAVALRY].wrapping_add(forces[ARTILLERY]) {
        cap = 1;
    }
    (
        min_int_1038_8680(forces[CAVALRY], cap),
        min_int_1038_8680(forces[ARTILLERY], cap),
    )
}

fn mounted_or_artillery_cap(strength: i16) -> i16 {
    *max_ptr_1038_8d92(&1, &(strength >> STRENGTH_PER_MOUNTED_OR_ARTILLERY))
}

/// Weighs the first ten of `nation`'s colonies with the invasion flag, filling `colonies`
/// and `weights`: the colony's tolerance plus 25, times its population, less 75 for each
/// defender on it, and never below the tolerance. Gives how many were weighed and the unit
/// on top of the last one's square.
fn weigh_the_colonies(
    game: &mut Game,
    host: &mut impl LandingHost,
    controls: &mut Controls,
    windows: &mut LandingWindows,
    nation: i16,
    colonies: &mut [i16; MOST_COLONIES_WEIGHED],
    weights: &mut [i16; MOST_COLONIES_WEIGHED],
) -> (usize, i16) {
    let rebels = nation as u8;
    let mut count = 0;
    let mut last_unit_seen = 0;
    for colony in 0..game.header.colony_count() {
        set_colony(game, colony);
        let record = &game.colonies[game.current.colony_record];
        let is_invaded = record.nation() == rebels && record.status() & INVASION_COLONY_FLAG != 0;
        if !is_invaded || count == MOST_COLONIES_WEIGHED {
            continue;
        }
        let population = i16::from(record.population());
        let square = current_colony_square(game);
        let tolerance = FULL_SUPPORT_PERCENT.wrapping_sub(colony_rebel(game));
        let weight = tolerance
            .wrapping_add(TOLERANCE_WEIGHT_ADDED)
            .wrapping_mul(population);
        last_unit_seen = top_unit_in_square(
            game,
            host,
            controls,
            windows.report,
            square.x,
            square.y,
            windows.fonts,
        );
        let defenders = stack_check(game, last_unit_seen, DEFENDERS_TALLY);
        let weight = weight.wrapping_sub(defenders.wrapping_mul(WEIGHT_OF_A_DEFENDER));
        weights[count] = max_int_1038_86a6(tolerance, weight);
        colonies[count] = i16::from(colony as u8);
        count += 1;
    }
    (count, last_unit_seen)
}

/// Each colony's strength, less one for each armed unit on the land around it where the
/// crown's units stand, down to nought.
fn defences_left(
    game: &mut Game,
    host: &mut impl LandingHost,
    controls: &mut Controls,
    windows: &mut LandingWindows,
    colonies: &[i16],
    last_unit_seen: i16,
) -> [i16; MOST_COLONIES_WEIGHED] {
    let crown = game.header.mother_country() as u8;
    let mut defences = [0i16; MOST_COLONIES_WEIGHED];
    let mut unit = last_unit_seen;
    for (defence, &colony) in defences.iter_mut().zip(colonies) {
        set_colony(game, colony);
        *defence = get_strength(game, host, controls, windows.report, windows.fonts);
        let centre = current_colony_square(game);
        for direction in 0..DIRECTION_COUNT {
            let (x, y) = game.steps.neighbour(centre.x, centre.y, direction);
            if terrain_is_ocean(game, x, y) {
                continue;
            }
            // BUG(1995) B10: whose units stand there is read from the unit last looked at,
            // before the square's own top unit is found.
            if unit_last_looked_at(game, unit).owner_nation() != crown {
                continue;
            }
            unit = top_unit_in_square(game, host, controls, windows.report, x, y, windows.fonts);
            while unit >= 0 && *defence > 0 {
                if is_armed(game, unit) {
                    *defence = defence.wrapping_sub(1);
                }
                unit = next_unit(&game.units, unit);
            }
        }
    }
    defences
}

/// The unit's record; with none, unit -1, the record before the unit table.
fn unit_last_looked_at(game: &Game, unit: i16) -> Unit {
    if unit < 0 {
        return unit_before_the_table(&game.colonies);
    }
    game.units.records[unit as usize]
}

fn is_armed(game: &Game, unit: i16) -> bool {
    let kind = game.units.records[unit as usize].kind();
    unit_type_byte(&game.unit_types, kind, ATTACK_OFFSET, ROUTINE) != 0
}

fn ship_holds(game: &Game) -> i16 {
    i16::from(unit_type_byte(
        &game.unit_types,
        UnitKind::MAN_O_WAR,
        HOLDS_OFFSET,
        ROUTINE,
    ))
}

/// The square of open sea beside the colony to anchor in: the first of those that score
/// best, or none when none scores above nought.
fn choose_anchorage(
    game: &mut Game,
    host: &mut impl LandingHost,
    controls: &mut Controls,
    windows: &mut LandingWindows,
    colony: Square,
    region: i16,
) -> Option<Square> {
    let mut best_score = 0;
    let mut best_square = None;
    for direction in 0..DIRECTION_COUNT {
        let (x, y) = game.steps.neighbour(colony.x, colony.y, direction);
        let square = Square { x, y };
        let Some(score) = anchorage_score(game, host, controls, windows, square, region) else {
            continue;
        };
        // BUG(1995) B10: the original also passes over a square scoring below nought,
        // which none does.
        if score > best_score {
            best_score = score;
            best_square = Some(square);
        }
    }
    best_square
}

/// One point for each square of free land of the colony's region beside a square of open
/// sea; a square with another power's man-of-war on it scores one. None for land, other
/// water, or no free land.
fn anchorage_score(
    game: &mut Game,
    host: &mut impl LandingHost,
    controls: &mut Controls,
    windows: &mut LandingWindows,
    square: Square,
    region: i16,
) -> Option<i16> {
    if !terrain_is_ocean(game, square.x, square.y)
        || continent_at(game, square.x, square.y) != OPEN_SEA
    {
        return None;
    }
    let free_land = (0..DIRECTION_COUNT)
        .map(|direction| game.steps.neighbour(square.x, square.y, direction))
        .filter(|&(x, y)| is_free_land_of_region(game, x, y, region))
        .count() as i16;
    if free_land == 0 {
        return None;
    }
    if is_a_rival_man_o_war_on(game, host, controls, windows, square) {
        return Some(SCORE_BESIDE_A_RIVAL_MAN_O_WAR);
    }
    Some(free_land)
}

fn is_free_land_of_region(game: &Game, x: i16, y: i16, region: i16) -> bool {
    !terrain_is_ocean(game, x, y) && land_region_at(game, x, y) == region && is_city(game, x, y) < 0
}

/// Whether the units on a square, when the one on top is not the crown's, include a
/// man-of-war.
fn is_a_rival_man_o_war_on(
    game: &mut Game,
    host: &mut impl LandingHost,
    controls: &mut Controls,
    windows: &mut LandingWindows,
    square: Square,
) -> bool {
    let top = top_unit_in_square(
        game,
        host,
        controls,
        windows.report,
        square.x,
        square.y,
        windows.fonts,
    );
    let crown = game.header.mother_country() as u8;
    if top < 0 || game.units.records[top as usize].owner_nation() == crown {
        return false;
    }
    let mut unit = top;
    let mut has_a_man_o_war = false;
    while unit >= 0 {
        has_a_man_o_war |= game.units.records[unit as usize].kind() == UnitKind::MAN_O_WAR;
        unit = next_unit(&game.units, unit);
    }
    has_a_man_o_war
}

/// Clears the anchorage, takes a man-of-war from the force and makes it there, seen by the
/// rebels, with the view on it and the music of war. False when the ship is not made.
fn anchor_the_ship(
    game: &mut Game,
    host: &mut impl LandingHost,
    clock: &mut dyn TickClock,
    controls: &mut Controls,
    windows: &mut LandingWindows,
    anchorage: Square,
    nation: i16,
) -> bool {
    let report = &mut *windows.report;
    let fonts = windows.fonts;
    purge_square(
        game,
        host,
        controls,
        report,
        anchorage.x as u8,
        anchorage.y as u8,
        fonts,
    );
    take_from_the_royal_force(game, MEN_O_WAR);
    let crown = game.header.mother_country();
    let ship = create_unit(
        game,
        host,
        clock,
        controls,
        report,
        i16::from(UnitKind::MAN_O_WAR.0),
        crown,
        anchorage.x,
        anchorage.y,
        fonts,
    );
    if ship < 0 {
        return false;
    }
    spot_unit(&mut game.units, ship, nation);
    set_center(
        game,
        host,
        controls,
        report,
        anchorage.x,
        anchorage.y,
        CURSOR_LEFT_IN_PLACE,
        fonts,
    );
    force_mood(game, host, clock, MOOD_OF_WAR);
    true
}

fn announce_the_invasion(
    game: &mut Game,
    host: &mut impl LandingHost,
    controls: &mut Controls,
    windows: &mut LandingWindows,
) {
    let colony_name = current_colony_name(game);
    set_name_slot_1038_8775(&mut game.message_arguments, COLONY_SLOT, &colony_name);
    popm(
        game,
        host,
        controls,
        windows.report,
        INVASION_TEXT,
        INVASION_FIGURE,
        windows.fonts,
    );
}

/// How the landing goes on the squares held by others: on a sweep that only measures, the
/// fewest defenders found so far and whether any were found; on the sweep after, the
/// squares with no more than those are assaulted.
struct Assault {
    is_measured: bool,
    is_under_way: bool,
    fewest_defenders: i16,
}

impl Assault {
    const NOT_MEASURED: Assault = Assault {
        is_measured: false,
        is_under_way: false,
        fewest_defenders: MORE_DEFENDERS_THAN_ANY,
    };
}

/// Sweeps the land beside both the anchorage and the colony until the troops are ashore,
/// at least three: each sweep puts one unit on each square of the colony's region that
/// can take one. A sweep that places nothing turns to the assault if defenders were
/// measured, and ends the landing otherwise or if the assault placed nothing either.
#[allow(clippy::too_many_arguments)]
fn land_the_troops(
    game: &mut Game,
    host: &mut impl LandingHost,
    clock: &mut dyn TickClock,
    controls: &mut Controls,
    windows: &mut LandingWindows,
    target: Target,
    anchorage: Square,
    region: i16,
    nation: i16,
) {
    let mut cap = mounted_or_artillery_cap(target.strength);
    let forces = game.header.royal_forces();
    if forces[REGULARS] >= REGULARS_THAT_CUT_THE_CAP {
        cap = min_int_1038_8680(MOST_MOUNTED_OR_ARTILLERY_WITH_REGULARS, cap);
    }
    if forces[REGULARS] >= forces[CAVALRY].wrapping_add(forces[ARTILLERY]) {
        cap = 1;
    }
    let mut landing = Landing {
        anchorage,
        region,
        nation,
        cap,
        cavalry_landed: 0,
        artillery_landed: 0,
        troops_left: max_int_1038_86a6(LEAST_TROOPS_LANDED, target.troops),
        assault: Assault::NOT_MEASURED,
    };
    while landing.troops_left != 0 {
        let has_placed = sweep(game, host, clock, controls, windows, &mut landing);
        let assault = &mut landing.assault;
        if has_placed {
            *assault = Assault::NOT_MEASURED;
        } else if assault.is_measured && !assault.is_under_way {
            assault.is_under_way = true;
        } else {
            landing.troops_left = 0;
        }
    }
}

/// Where a wave lands and how far it has got.
struct Landing {
    anchorage: Square,
    region: i16,
    nation: i16,
    cap: i16,
    cavalry_landed: i16,
    artillery_landed: i16,
    troops_left: i16,
    assault: Assault,
}

/// One pass over the squares around the anchorage; whether a unit was put ashore. Making a
/// unit that fails ends the landing.
fn sweep(
    game: &mut Game,
    host: &mut impl LandingHost,
    clock: &mut dyn TickClock,
    controls: &mut Controls,
    windows: &mut LandingWindows,
    landing: &mut Landing,
) -> bool {
    let mut has_placed = false;
    for direction in 0..DIRECTION_COUNT {
        let anchorage = landing.anchorage;
        let (x, y) = game.steps.neighbour(anchorage.x, anchorage.y, direction);
        let square = Square { x, y };
        if !is_beach_of_the_colony(game, square, landing.region) || landing.troops_left <= 0 {
            continue;
        }
        let Some((kind, is_contested)) =
            kind_landed_on(game, host, controls, windows, square, landing)
        else {
            continue;
        };
        if game.header.royal_forces()[kind] <= 0 {
            continue;
        }
        if !put_ashore(
            game,
            host,
            clock,
            controls,
            windows,
            landing,
            kind,
            square,
            is_contested,
        ) {
            landing.troops_left = 0;
            break;
        }
        take_from_the_royal_force(game, kind);
        landing.troops_left = landing.troops_left.wrapping_sub(1);
        has_placed = true;
    }
    has_placed
}

/// Land of the colony's region, with no colony or settlement, beside the colony.
fn is_beach_of_the_colony(game: &Game, square: Square, region: i16) -> bool {
    if terrain_is_ocean(game, square.x, square.y) || is_city(game, square.x, square.y) >= 0 {
        return false;
    }
    let colony = current_colony_square(game);
    if square.x.wrapping_sub(colony.x).wrapping_abs() > 1
        || square.y.wrapping_sub(colony.y).wrapping_abs() > 1
    {
        return false;
    }
    land_region_at(game, square.x, square.y) == region
}

/// The kind of troop to put on a square, and whether it is taken from its defenders. On the
/// crown's squares cavalry while fewer than the cap have landed, then artillery, then
/// regulars. On others, regulars in an assault on a square with no more than the fewest
/// defenders; none while they are only measured.
fn kind_landed_on(
    game: &mut Game,
    host: &mut impl LandingHost,
    controls: &mut Controls,
    windows: &mut LandingWindows,
    square: Square,
    landing: &mut Landing,
) -> Option<(usize, bool)> {
    let crown = game.header.mother_country() as u8;
    if owner_of(game, square.x, square.y) as u8 == crown {
        return Some((mounted_or_artillery_kind(game, landing), false));
    }
    let top = top_unit_in_square(
        game,
        host,
        controls,
        windows.report,
        square.x,
        square.y,
        windows.fonts,
    );
    let defenders = stack_check(game, top, FIGHTERS_TALLY);
    let assault = &mut landing.assault;
    if !assault.is_under_way {
        if defenders < assault.fewest_defenders {
            assault.is_measured = true;
            assault.fewest_defenders = defenders;
        }
        return None;
    }
    if defenders > assault.fewest_defenders {
        return None;
    }
    Some((REGULARS, true))
}

fn mounted_or_artillery_kind(game: &Game, landing: &mut Landing) -> usize {
    let forces = game.header.royal_forces();
    if landing.cavalry_landed < landing.cap && forces[CAVALRY] != 0 {
        landing.cavalry_landed = landing.cavalry_landed.wrapping_add(1);
        return CAVALRY;
    }
    if landing.artillery_landed < landing.cap && forces[ARTILLERY] != 0 {
        landing.artillery_landed = landing.artillery_landed.wrapping_add(1);
        return ARTILLERY;
    }
    REGULARS
}

/// Makes a unit of the kind for the crown, its turn over and seen by the rebels, slides it
/// from the anchorage onto the square, clearing the square first when taken from its
/// defenders, and draws the colony's surroundings afresh. False when the unit is not made.
#[allow(clippy::too_many_arguments)]
fn put_ashore(
    game: &mut Game,
    host: &mut impl LandingHost,
    clock: &mut dyn TickClock,
    controls: &mut Controls,
    windows: &mut LandingWindows,
    landing: &Landing,
    kind: usize,
    square: Square,
    is_contested: bool,
) -> bool {
    let report = &mut *windows.report;
    let fonts = windows.fonts;
    let crown = game.header.mother_country();
    let unit_kind = type_of_army(game, kind as i16, crown);
    let mut soldier = create_unit(
        game,
        host,
        clock,
        controls,
        report,
        i16::from(unit_kind.0),
        crown,
        TROOPS_MADE_OFF_THE_MAP.x,
        TROOPS_MADE_OFF_THE_MAP.y,
        fonts,
    );
    if soldier < 0 {
        return false;
    }
    end_unit_turn(game, soldier);
    spot_unit(&mut game.units, soldier, landing.nation);
    let anchorage = landing.anchorage;
    map_win_slide_icon(
        game,
        host,
        controls,
        report,
        windows.mini_map,
        soldier,
        SLIDE_FLAGS,
        (anchorage.x, anchorage.y),
        (square.x, square.y),
        fonts,
    );
    if is_contested {
        purge_square(
            game,
            host,
            controls,
            report,
            square.x as u8,
            square.y as u8,
            fonts,
        );
        soldier = top_unit_in_square(
            game,
            host,
            controls,
            report,
            TROOPS_MADE_OFF_THE_MAP.x,
            TROOPS_MADE_OFF_THE_MAP.y,
            fonts,
        );
    }
    relocate_stacked_units(game, host, controls, report, soldier, square, fonts);
    let colony = current_colony_square(game);
    draw_map_region(
        game,
        host,
        controls,
        report,
        windows.mini_map,
        colony.x.wrapping_sub(SQUARES_AROUND_REDRAWN),
        colony.y.wrapping_sub(SQUARES_AROUND_REDRAWN),
        SIDE_REDRAWN,
        SIDE_REDRAWN,
        true,
        fonts,
    );
    true
}

fn take_from_the_royal_force(game: &mut Game, kind: usize) {
    let mut forces = game.header.royal_forces();
    forces[kind] = forces[kind].wrapping_sub(1);
    game.header.set_royal_forces(forces);
}

fn current_colony_square(game: &Game) -> Square {
    let record = &game.colonies[game.current.colony_record];
    Square {
        x: i16::from(record.x()),
        y: i16::from(record.y()),
    }
}

fn current_colony_name(game: &Game) -> Vec<u8> {
    let record = &game.colonies[game.current.colony_record];
    terminated_text(&record.0, NAME_OFFSET, ROUTINE).to_vec()
}
