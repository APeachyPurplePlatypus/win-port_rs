//! Pioneers' work on the square they stand on: the orders to build a road and to clear a
//! forest or plow, and each turn of that work.

use std::ops::Range;

use crate::arithmetic::{max_int_1028_e350, min_int_1028_e376};
use crate::colony;
use crate::colony_facts::{get_warehouse, has_building};
use crate::control_chain::Controls;
use crate::diplomacy::get_treaty;
use crate::game::Game;
use crate::host::{
    Drawing, Handlers, MessageBoard, Resources, SystemControls, TickClock, WindowSystem,
};
use crate::map_planes::{
    feature_get, feature_loc, feature_set, is_colony, land_region_at, map_loc, terrain_at,
    ROAD_FEATURE, SETTLEMENT_FEATURE,
};
use crate::map_redraw::{draw_map_region, possibly_center};
use crate::message_arguments::{
    popup_say, set_name_slot_1028_e412, set_text_arg_i_1008_cda6, set_text_arg_i_1028_e3ee,
};
use crate::mini_map_highlight::MiniMapPicture;
use crate::nation::{european_controls, is_played_by_human, EUROPEAN_NATION_COUNT};
use crate::nation_words::get_adjective;
use crate::nearest::{find_close_colony, find_close_village};
use crate::pioneer::use_tools;
use crate::popup::Popup;
use crate::popup_closing::popup_dtor;
use crate::popup_lists::popup_grey;
use crate::popup_making::popup_ctor;
use crate::popup_running::popup_run_thunk_1008_cd83;
use crate::popup_text::PopupFonts;
use crate::record::{field_position, table_byte};
use crate::terrain::{TerrainFacts, WORK_TURNS_OFFSET, YIELDS_OFFSET};
use crate::text::terminated_text;
use crate::text_dialogs::{popi, popm, show_plain_dialog_1008_cd53};
use crate::treasury::{check_gold, subtract_gold};
use crate::tribe::LAND_SALES_OFFSET;
use crate::tribe_alarm::piss_off;
use crate::tribe_reach::tribe_radius;
use crate::unit::{Orders, Specialty, Unit};
use crate::unit_turn::end_unit_turn;
use crate::village::{buy_this, village_bribe};
use crate::window_classes::ReportWindowParts;

const ROAD_ROUTINE: &str = "perform_orders_road";

/// Set on land once a power has paid for it or taken it.
const CLAIM_SETTLED_FEATURE: u8 = 0x10;
/// Any nation and any body of land, to the searches for the nearest colony or settlement.
const ANY: i16 = -1;
/// The hammers a power's colony gets when one of its roads is finished.
const ROAD_BONUS_HAMMERS: i16 = 10;
/// The game flags that show the natives' moves and the foreign powers' moves.
const NATIVES_WATCHED: i16 = 0x8000_u16 as i16;
const FOREIGN_POWERS_WATCHED: i16 = 0x4000;
/// The squares redrawn around finished work: those next to it and its own.
const SQUARES_AROUND_WORK: i16 = 3;
/// The alarm a road raises in a tribe whose land it is built on, before the difficulty.
const ROAD_ALARM: i16 = 3;
/// The distances within which a tribe's alarm is raised twice and three times over.
const NEAR: i16 = 2;
const NEXT_TO: i16 = 1;

const CLEAR_ROUTINE: &str = "perform_orders_clear";

/// The forests: two bands of eight kinds, the second ending where the arctic starts.
const FORESTS: Range<i16> = 8..24;
/// Each forest's terrain lies this far above the open land it is cleared to, in either band.
const FOREST_ABOVE_ITS_CLEARING: u8 = 8;
const OCEAN: i16 = 25;
const SEA_LANE: i16 = 26;
const PLOWED_FEATURE: u8 = 0x40;
/// Clearing or plowing takes this many turns more than the terrain's work turns.
const CLEARING_EXTRA_TURNS: i16 = 2;
/// The farthest a colony may be from a cleared forest to get its lumber.
const LUMBER_REACH: i16 = 3;
const LUMBER: usize = 5;
const LUMBER_YIELD_OFFSET: usize = YIELDS_OFFSET + LUMBER;
const LUMBER_MILL: i16 = 36;
/// The yield of lumber a colony without a lumber mill gets from any forest.
const LUMBER_WITHOUT_MILL: i16 = 1;
const LUMBER_PER_YIELD: i16 = 20;
const CLEARCUT_TEXT: &[u8] = b"CLEARCUT";
const CLEARCUT_FIGURE: i16 = 5;
const LUMBER_NUMBER: i16 = 0;
const COLONY_NAME_SLOT: i16 = 0;
/// The alarm clearing a forest raises in a tribe whose land it stood on, before the
/// difficulty.
const CLEARING_ALARM: i16 = 5;

const ROAD_ORDERS_ROUTINE: &str = "orders_road";
const CLEARING_ORDERS_ROUTINE: &str = "orders_clear";
const ORDERS_POPUP_BYTES: u16 = 0x800;
const NO_ROAD_TEXT: &[u8] = b"NOROAD";
const NO_PLOW_TEXT: &[u8] = b"NOPLOW";
const REFUSAL_FIGURE: i16 = 3;
const INDIAN_ROAD_TEXT: &[u8] = b"INDIANROAD";
const INDIAN_FOREST_TEXT: &[u8] = b"INDIANFOREST";
const INDIAN_BRIBE_TEXT: &[u8] = b"INDIANBRIBE";
const PEACE_TREATY: i16 = 0x40;
const TRIBE_NAME_SLOT: i16 = 0;
const PRICE_NUMBER: i16 = 1;
const PLAIN_DIALOG: i16 = 0;
/// The item that pays the tribe, greyed when the treasury is short.
const PAY_ITEM: i16 = 1;
const GREYED: i16 = 1;
/// The popup answers with the id of the item picked and one more: the first cancels the
/// order, the second pays.
const ORDER_CANCELLED: i16 = 1;
const LAND_PAID_FOR: i16 = 2;

/// The original's `orders_road`: gives the selected unit the order to build a road on its
/// square and does its first turn of the work. A square with a road or a settlement is
/// refused. On land a tribe at peace with the nation on turn claims, and nobody has paid for,
/// the player is asked to pay the tribe first, and may cancel the order instead.
pub fn orders_road(
    game: &mut Game,
    host: &mut (impl Drawing + Handlers + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    mini_map: &MiniMapPicture,
    fonts: PopupFonts,
) {
    let mut popup = Popup::default();
    popup_ctor(
        host,
        &mut popup,
        ORDERS_POPUP_BYTES,
        fonts.normal,
        &game.control_look,
    );
    let unit_index = game.header.selected_unit();
    let unit = unit_record(game, unit_index, ROAD_ORDERS_ROUTINE);
    let (x, y) = (i16::from(unit.x()), i16::from(unit.y()));
    let region = land_region_at(game, x, y);
    if feature_get(game, x, y) & (SETTLEMENT_FEATURE | ROAD_FEATURE) != 0 {
        popm(
            game,
            host,
            controls,
            report,
            NO_ROAD_TEXT,
            REFUSAL_FIGURE,
            fonts,
        );
    } else {
        let asking = PaymentAsked {
            unit_index,
            square: (x, y),
            text: INDIAN_ROAD_TEXT,
        };
        let claim = settlement_claiming(game, (x, y), region);
        let is_cancelled = claim.is_some_and(|settlement| {
            !is_work_paid_for(
                game, host, controls, report, &mut popup, &asking, settlement, fonts,
            )
        });
        if !is_cancelled {
            unit_record_mut(game, unit_index).set_orders(Orders::BUILD_ROAD);
            perform_orders_road(game, host, controls, report, mini_map, unit_index, fonts);
        }
    }
    popup_dtor(game, host, controls, report, &mut popup, fonts.normal);
}

/// The original's `orders_clear`: gives the selected unit the order to clear the forest on
/// its square, or plow it, and does its first turn of the work. A square plowed already is
/// refused. A forest on land a tribe at peace with the nation on turn claims, and nobody has
/// paid for, is cleared only once the player is asked to pay the tribe, and may cancel the
/// order instead.
pub fn orders_clear(
    game: &mut Game,
    host: &mut (impl Drawing + Handlers + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    mini_map: &MiniMapPicture,
    fonts: PopupFonts,
) {
    let mut popup = Popup::default();
    popup_ctor(
        host,
        &mut popup,
        ORDERS_POPUP_BYTES,
        fonts.normal,
        &game.control_look,
    );
    let unit_index = game.header.selected_unit();
    let unit = unit_record(game, unit_index, CLEARING_ORDERS_ROUTINE);
    let (x, y) = (i16::from(unit.x()), i16::from(unit.y()));
    let region = land_region_at(game, x, y);
    let terrain = terrain_at(game, x, y);
    if feature_get(game, x, y) & PLOWED_FEATURE != 0 {
        popm(
            game,
            host,
            controls,
            report,
            NO_PLOW_TEXT,
            REFUSAL_FIGURE,
            fonts,
        );
    } else {
        let asking = PaymentAsked {
            unit_index,
            square: (x, y),
            text: INDIAN_FOREST_TEXT,
        };
        let claim =
            settlement_claiming(game, (x, y), region).filter(|_| FORESTS.contains(&terrain));
        let is_cancelled = claim.is_some_and(|settlement| {
            !is_work_paid_for(
                game, host, controls, report, &mut popup, &asking, settlement, fonts,
            )
        });
        if !is_cancelled {
            unit_record_mut(game, unit_index).set_orders(Orders::PLOW);
            perform_orders_clear(game, host, controls, report, mini_map, unit_index, fonts);
        }
    }
    popup_dtor(game, host, controls, report, &mut popup, fonts.normal);
}

/// The nearest settlement on the square's land, when it is not a colony's, its tribe's reach
/// takes in the square, the tribe is at peace with the nation on turn, and nobody has paid
/// for the square. The nearest settlement and its tribe are made current on the way.
fn settlement_claiming(game: &mut Game, (x, y): (i16, i16), region: i16) -> Option<i16> {
    if is_colony(game, x, y) >= 0 {
        return None;
    }
    let settlement = find_close_village(game, x, y, ANY, region);
    if settlement < 0 {
        return None;
    }
    if game.nearest_distance > tribe_radius(&game.tribes, game.current.tribe_requested) {
        return None;
    }
    let turn_nation = game.header.turn_nation();
    let treaty = get_treaty(
        &game.nations,
        &game.tribes,
        game.current.tribe_nation,
        turn_nation,
    );
    let is_at_peace = treaty & PEACE_TREATY != 0;
    let is_paid_for = feature_get(game, x, y) & CLAIM_SETTLED_FEATURE != 0;
    (is_at_peace && !is_paid_for).then_some(settlement)
}

/// What the player is asked to pay for: the unit given the order, its square, and the
/// message that asks.
struct PaymentAsked {
    unit_index: i16,
    square: (i16, i16),
    text: &'static [u8],
}

/// Asks the player whether to pay the settlement's tribe for the work on its land. Paying
/// settles the claim; cancelling ends the unit's turn without orders and gives false. A
/// tribe asking nothing is not asked about.
#[allow(clippy::too_many_arguments)]
fn is_work_paid_for(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    popup: &mut Popup,
    asking: &PaymentAsked,
    settlement: i16,
    fonts: PopupFonts,
) -> bool {
    let turn_nation = game.header.turn_nation();
    let (x, y) = asking.square;
    let tribe_adjective = get_adjective(game, game.current.tribe_nation);
    popup_say(game, TRIBE_NAME_SLOT, tribe_adjective);
    let price = village_bribe(game, settlement, turn_nation, x, y);
    if price <= 0 {
        return true;
    }
    set_text_arg_i_1008_cda6(&mut game.message_arguments, PRICE_NUMBER, price);
    show_plain_dialog_1008_cd53(
        game,
        host,
        controls,
        report,
        popup,
        asking.text,
        PLAIN_DIALOG,
        fonts,
    );
    if check_gold(&game.nations, turn_nation) < i32::from(price) {
        popup_grey(popup, PAY_ITEM, GREYED);
    }
    let tribe = game.current.tribe_requested;
    game.popup_tribe = tribe;
    match popup_run_thunk_1008_cd83(game, host, controls, popup, report) {
        ORDER_CANCELLED => {
            unit_record_mut(game, asking.unit_index).set_orders(Orders::NONE);
            end_unit_turn(game, asking.unit_index);
            false
        }
        LAND_PAID_FOR => {
            let sales = &mut game.tribes[game.current.tribe_record].0[LAND_SALES_OFFSET];
            *sales = sales.wrapping_add(1);
            subtract_gold(&mut game.nations, turn_nation, i32::from(price));
            feature_set(game, x, y, i16::from(CLAIM_SETTLED_FEATURE), true);
            popi(
                game,
                host,
                controls,
                report,
                INDIAN_BRIBE_TEXT,
                tribe,
                fonts,
            );
            true
        }
        _ => true,
    }
}

/// The original's `perform_orders_road`: a turn of the unit's work on a road on its square.
/// Once the terrain's work turns are done (half for a hardy pioneer), the road is built:
/// the power's colony nearest the square gets hammers, the square is redrawn where the
/// player watches the nation on turn, the work costs tools, and a tribe whose land it is
/// may be alarmed. A square with a road or a settlement already only loses the unit's
/// orders.
#[allow(clippy::too_many_arguments)]
pub fn perform_orders_road(
    game: &mut Game,
    host: &mut (impl Drawing + Handlers + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    mini_map: &MiniMapPicture,
    unit_index: i16,
    fonts: PopupFonts,
) {
    let unit = unit_record(game, unit_index, ROAD_ROUTINE);
    let (x, y) = (i16::from(unit.x()), i16::from(unit.y()));
    let nation = unit.owner_nation();
    let region = land_region_at(game, x, y);
    let terrain = terrain_at(game, x, y);
    if *feature_loc(game, x, y) & (ROAD_FEATURE | SETTLEMENT_FEATURE) != 0 {
        unit_record_mut(game, unit_index).set_orders(Orders::NONE);
        return;
    }
    end_unit_turn(game, unit_index);
    let turns = i16::from(work_turns(game, terrain, ROAD_ROUTINE));
    if !is_work_finished(game, unit_index, turns) {
        return;
    }
    if game.header.colony_count() != 0 {
        find_close_colony(game, x, y, ANY, ANY);
        let colony = &mut game.colonies[game.current.colony_record];
        if colony.nation() == nation {
            colony.set_bonus_hammers(colony.bonus_hammers().wrapping_add(ROAD_BONUS_HAMMERS));
        }
    }
    let square = (x, y);
    if is_turn_watched(game) {
        possibly_center(game, host, controls, report, square, square, true, fonts);
    }
    *feature_loc(game, x, y) |= ROAD_FEATURE;
    use_tools_and_tell(game, host, controls, report, unit_index, fonts);
    if is_turn_watched(game) {
        redraw_around(game, host, controls, report, mini_map, square, fonts);
    }
    alarm_the_tribe_whose_land_it_is(
        game,
        host,
        controls,
        report,
        square,
        region,
        nation,
        ROAD_ALARM,
        fonts,
        ROAD_ROUTINE,
    );
}

/// The original's `perform_orders_clear`: a turn of the unit's work clearing the forest on
/// its square, or plowing it where there is none. Once the terrain's work turns and two
/// more are done (half for a hardy pioneer), a forest gives lumber to the power's colony
/// nearby and turns into its open land, and open land is plowed; the square is redrawn
/// where the player watches the nation on turn, the work costs tools, and a tribe whose
/// land the forest stood on may be alarmed. A square plowed already, or water, only loses
/// the unit's orders.
#[allow(clippy::too_many_arguments)]
pub fn perform_orders_clear(
    game: &mut Game,
    host: &mut (impl Drawing + Handlers + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    mini_map: &MiniMapPicture,
    unit_index: i16,
    fonts: PopupFonts,
) {
    let unit = unit_record(game, unit_index, CLEAR_ROUTINE);
    let (x, y) = (i16::from(unit.x()), i16::from(unit.y()));
    let nation = unit.owner_nation();
    let region = land_region_at(game, x, y);
    let terrain = terrain_at(game, x, y);
    let is_forest = FORESTS.contains(&terrain);
    if !is_forest && !can_be_plowed(game, x, y, terrain) {
        unit_record_mut(game, unit_index).set_orders(Orders::NONE);
        return;
    }
    end_unit_turn(game, unit_index);
    let turns = i16::from(work_turns(game, terrain, CLEAR_ROUTINE)) + CLEARING_EXTRA_TURNS;
    if !is_work_finished(game, unit_index, turns) {
        return;
    }
    let square = (x, y);
    if is_forest && game.header.colony_count() != 0 {
        give_the_lumber(
            game, host, controls, report, square, unit_index, terrain, fonts,
        );
    }
    if is_turn_watched(game) {
        possibly_center(game, host, controls, report, square, square, true, fonts);
    }
    if is_forest {
        let terrain_byte = map_loc(game, x, y);
        *terrain_byte = terrain_byte.wrapping_sub(FOREST_ABOVE_ITS_CLEARING);
    } else {
        *feature_loc(game, x, y) |= PLOWED_FEATURE;
    }
    use_tools_and_tell(game, host, controls, report, unit_index, fonts);
    if is_turn_watched(game) {
        redraw_around(game, host, controls, report, mini_map, square, fonts);
    }
    if is_forest {
        alarm_the_tribe_whose_land_it_is(
            game,
            host,
            controls,
            report,
            square,
            region,
            nation,
            CLEARING_ALARM,
            fonts,
            CLEAR_ROUTINE,
        );
    }
}

/// Whether open land can be plowed: it is not plowed already, and not water.
fn can_be_plowed(game: &Game, x: i16, y: i16, terrain: i16) -> bool {
    feature_get(game, x, y) & PLOWED_FEATURE == 0 && terrain != OCEAN && terrain != SEA_LANE
}

/// Gives the lumber of a cleared forest to the unit's power's colony nearest it, when that
/// is close enough, as much as its warehouse has room for, and tells a human player how
/// much came.
#[allow(clippy::too_many_arguments)]
fn give_the_lumber(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    (x, y): (i16, i16),
    unit_index: i16,
    terrain: i16,
    fonts: PopupFonts,
) {
    let unit = unit_record(game, unit_index, CLEAR_ROUTINE);
    let colony = find_close_colony(game, x, y, i16::from(unit.owner_nation()), ANY);
    if colony < 0 || game.nearest_distance > LUMBER_REACH {
        return;
    }
    let is_hardy = unit.specialty() == Specialty::PIONEER;
    let lumber = lumber_cleared(game, terrain, is_hardy);
    let record = &game.colonies[game.current.colony_record];
    let stock = record.stock(LUMBER);
    let room = get_warehouse(game).wrapping_sub(stock);
    let given = max_int_1028_e350(0, min_int_1028_e376(lumber, room));
    let colony_name = terminated_text(&record.0, colony::NAME_OFFSET, CLEAR_ROUTINE).to_vec();
    let controls_of_powers = european_controls(&game.nation_texts);
    if given != 0 && is_played_by_human(unit.owner_nation(), &controls_of_powers) {
        set_text_arg_i_1028_e3ee(&mut game.message_arguments, LUMBER_NUMBER, given);
        set_name_slot_1028_e412(&mut game.message_arguments, COLONY_NAME_SLOT, &colony_name);
        popm(
            game,
            host,
            controls,
            report,
            CLEARCUT_TEXT,
            CLEARCUT_FIGURE,
            fonts,
        );
    }
    let record = &mut game.colonies[game.current.colony_record];
    record.set_stock(LUMBER, stock.wrapping_add(given));
}

/// The lumber a forest gives the current colony: its yield, one more where the colony's
/// square has a road, but one alone without a lumber mill; twenty times that, doubled for
/// a hardy pioneer.
fn lumber_cleared(game: &Game, terrain: i16, is_hardy: bool) -> i16 {
    let position = field_position::<TerrainFacts>(terrain, LUMBER_YIELD_OFFSET);
    let mut yield_of_lumber = i16::from(table_byte(&game.terrain_facts, position, CLEAR_ROUTINE));
    let record = &game.colonies[game.current.colony_record];
    let colony_square = feature_get(game, i16::from(record.x()), i16::from(record.y()));
    if colony_square & (SETTLEMENT_FEATURE | ROAD_FEATURE) != 0 {
        yield_of_lumber += 1;
    }
    if has_building(game, LUMBER_MILL) == 0 {
        yield_of_lumber = LUMBER_WITHOUT_MILL;
    }
    (yield_of_lumber * LUMBER_PER_YIELD) << u32::from(is_hardy)
}

fn unit_record(game: &Game, unit_index: i16, routine: &str) -> Unit {
    *game
        .units
        .records
        .get(unit_index as usize)
        .unwrap_or_else(|| panic!("{routine} reads unit {unit_index}, past the unit table"))
}

fn unit_record_mut(game: &mut Game, unit_index: i16) -> &mut Unit {
    &mut game.units.records[unit_index as usize]
}

/// How many turns of work a kind of terrain takes.
pub(crate) fn work_turns(game: &Game, terrain: i16, routine: &str) -> u8 {
    let position = field_position::<TerrainFacts>(terrain, WORK_TURNS_OFFSET);
    table_byte(&game.terrain_facts, position, routine)
}

/// Counts a turn of the unit's work and, once it has worked `turns` (half that for a hardy
/// pioneer), clears its count and its orders and gives whether the work is finished. The
/// turns are compared as a byte, as the original does.
fn is_work_finished(game: &mut Game, unit_index: i16, turns: i16) -> bool {
    let unit = unit_record_mut(game, unit_index);
    let worked = unit.counter().wrapping_add(1);
    unit.set_counter(worked);
    let needed = if unit.specialty() == Specialty::PIONEER {
        turns >> 1
    } else {
        turns
    };
    if worked < needed as u8 {
        return false;
    }
    unit.set_counter(0);
    unit.set_orders(Orders::NONE);
    true
}

/// Whether the player sees the moves of the nation on turn: their own, or every native's or
/// foreign power's while the whole map is shown and the game's options say so.
fn is_turn_watched(game: &Game) -> bool {
    let header = &game.header;
    let turn_nation = header.turn_nation();
    if turn_nation == header.view_nation() {
        return true;
    }
    let watching_flag = if turn_nation >= i16::from(EUROPEAN_NATION_COUNT) {
        NATIVES_WATCHED
    } else {
        FOREIGN_POWERS_WATCHED
    };
    header.is_whole_map_shown() && header.game_flags() & watching_flag != 0
}

fn redraw_around(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    mini_map: &MiniMapPicture,
    (x, y): (i16, i16),
    fonts: PopupFonts,
) {
    draw_map_region(
        game,
        host,
        controls,
        report,
        mini_map,
        x.wrapping_sub(1),
        y.wrapping_sub(1),
        SQUARES_AROUND_WORK,
        SQUARES_AROUND_WORK,
        true,
        fonts,
    );
}

/// Takes the work's tools from the unit, telling its player when they run out.
fn use_tools_and_tell(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    unit_index: i16,
    fonts: PopupFonts,
) {
    let european_controls = european_controls(&game.nation_texts);
    let mut message = MessageAsked::default();
    use_tools(
        &mut game.units,
        &european_controls,
        unit_index as usize,
        &mut message,
    );
    if let Some((text_key, figure)) = message.asked {
        popm(
            game,
            host,
            controls,
            report,
            text_key.as_bytes(),
            figure,
            fonts,
        );
    }
}

/// The message `use_tools` asks for, shown once it returns: telling the player is the last
/// thing it does.
#[derive(Default)]
struct MessageAsked {
    asked: Option<(String, i16)>,
}

impl MessageBoard for MessageAsked {
    fn show_message(&mut self, text_key: &str, original_argument: i16) -> i16 {
        self.asked = Some((text_key.to_owned(), original_argument));
        0
    }
}

/// When the nearest settlement on the same land is close enough for its tribe to claim the
/// square, and the square is neither paid for nor a colony's, the nation pays for it or the
/// tribe is alarmed: by `alarm` and the difficulty for a human player on turn, twice that
/// within two squares and three times that next to it.
#[allow(clippy::too_many_arguments)]
fn alarm_the_tribe_whose_land_it_is(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    (x, y): (i16, i16),
    region: i16,
    nation: u8,
    alarm: i16,
    fonts: PopupFonts,
    routine: &str,
) {
    let settlement = find_close_village(game, x, y, ANY, region);
    let is_claimable = settlement >= 0
        && feature_get(game, x, y) & CLAIM_SETTLED_FEATURE == 0
        && is_colony(game, x, y) < 0;
    if !is_claimable {
        return;
    }
    let tribe = game.current.tribe_requested;
    let distance = game.nearest_distance;
    let nation = i16::from(nation);
    if distance > tribe_radius(&game.tribes, tribe) || buy_this(game, settlement, nation, x, y) {
        return;
    }
    let step = alarm.wrapping_add(human_difficulty_on_turn(game, routine));
    let mut raised = step;
    // BUG(1995) B18: next to the settlement both nearer steps apply, tripling the alarm.
    if distance <= NEAR {
        raised = raised.wrapping_add(step);
    }
    if distance <= NEXT_TO {
        raised = raised.wrapping_add(step);
    }
    piss_off(game, host, controls, report, tribe, nation, raised, fonts);
}

/// The level of difficulty while a human power is on turn, else nought.
///
/// Panics for a nation on turn below nought, whose control the original reads before the
/// table of powers.
fn human_difficulty_on_turn(game: &Game, routine: &str) -> i16 {
    let turn_nation = game.header.turn_nation();
    assert!(
        turn_nation >= 0,
        "{routine} reads the control of nation {turn_nation}, before the powers' table"
    );
    let controls = european_controls(&game.nation_texts);
    if is_played_by_human(turn_nation as u8, &controls) {
        i16::from(game.header.difficulty())
    } else {
        0
    }
}
