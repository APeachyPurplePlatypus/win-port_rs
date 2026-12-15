//! The mercenaries a European power may offer the player before the War of Independence.

use crate::allied_landing::{allied_invasion, LandingHost, LandingWindows};
use crate::control_chain::Controls;
use crate::diplomacy::{get_treaty, PEACE_TERM};
use crate::game::{Game, FORCE_KINDS};
use crate::host::TickClock;
use crate::message_arguments::{set_name_slot_1038_8775, set_text_arg_i_1038_86cc};
use crate::named_lines::popup_country;
use crate::nation::{Nation, GOLD_OFFSET};
use crate::random::rand_range;
use crate::record::{field_position, table_i16, table_i32, write_table_i32};
use crate::text::{comma_string, say_number, say_string, space_string, terminated_text};
use crate::text_dialogs::popm;
use crate::unit::UnitKind;
use crate::unit_type::{self, UnitType};

const ROUTINE: &str = "buy_mercs";

/// An offer is made on one turn in this many and one.
const TURNS_BETWEEN_OFFERS: i16 = 20;
const LAST_EUROPEAN_POWER: i16 = 3;

const REGULARS: usize = 0;
const CAVALRY: usize = 1;
const ARTILLERY: usize = 3;
const FEWEST_REGULARS: i16 = 1;
const MOST_REGULARS: i16 = 3;

/// In wartime an offer is made on one turn in this many and one.
const TURNS_BETWEEN_WARTIME_OFFERS: i16 = 2;
/// In wartime at least two regulars are offered, and one more for each two levels of
/// difficulty below the highest.
const FEWEST_WARTIME_REGULARS: i16 = 2;
const HIGHEST_DIFFICULTY: i16 = 4;

/// Each soldier costs eight hundred, up to six hundred more by chance and two hundred more
/// for each level of difficulty; cavalry and artillery cost twice that.
const LEAST_PRICE_OF_A_SOLDIER: i16 = 800;
const LEAST_WARTIME_PRICE_OF_A_SOLDIER: i16 = 600;
const MOST_HUNDREDS_ADDED_BY_CHANCE: i16 = 6;
const PRICE_OF_A_HUNDRED: i16 = 100;
const PRICE_OF_A_LEVEL_OF_DIFFICULTY: i16 = 200;
const SHARES_OF_A_MOUNTED_OR_ARTILLERY_SOLDIER: i16 = 2;

/// The original's buffer for the line that names the soldiers offered.
const OFFER_LINE_BYTES: usize = 0x50;

const NATION_SLOT: i16 = 0;
const CAPITAL_KEPT: i16 = 0;
const PRICE_ARGUMENT: i16 = 0;
const OFFER_SLOT: i16 = 1;
const OFFER_TEXT: &[u8] = b"MERCENARIES";
const OFFER_FIGURE: i16 = 1;
/// The answer that pays for the mercenaries.
const PAID: i16 = 2;
const LANDING_OF_MERCENARIES: i16 = 1;

/// The original's `buy_mercs`: before independence, one turn in twenty-one, a European power
/// picked at random, the player's own or one at peace with it, offers a few regulars and
/// perhaps artillery at a price set by chance and the difficulty. When the treasury holds
/// the price the offer is put to the player, and paid for it lands as mercenaries beside
/// one of the player's colonies.
pub fn buy_mercs(
    game: &mut Game,
    host: &mut impl LandingHost,
    clock: &mut dyn TickClock,
    controls: &mut Controls,
    windows: &mut LandingWindows,
) {
    if game.header.is_independence_declared() {
        return;
    }
    if rand_range(&mut game.random, 0, TURNS_BETWEEN_OFFERS) != 0 {
        return;
    }
    let offering_power = rand_range(&mut game.random, 0, LAST_EUROPEAN_POWER);
    game.header.set_mercenary_nation(offering_power);
    if !is_free_to_offer(game, offering_power) {
        return;
    }
    game.mercenaries_offered = soldiers_offered(game);
    let price = price_of_the_offer(game, LEAST_PRICE_OF_A_SOLDIER);
    // The regulars offered are named as dragoons, as the original names them.
    let offer_line = line_naming_the_offer(game, UnitKind::DRAGOONS);
    put_the_offer(game, host, clock, controls, windows, price, &offer_line);
}

/// The rebels' offer of mercenaries during the War of Independence, one turn in three: two
/// regulars or more, more at the lower levels of difficulty, and a cavalry or an artillery,
/// from the power that last offered, at six hundred a soldier before chance and difficulty.
pub(crate) fn offer_wartime_mercenaries(
    game: &mut Game,
    host: &mut impl LandingHost,
    clock: &mut dyn TickClock,
    controls: &mut Controls,
    windows: &mut LandingWindows,
) {
    if rand_range(&mut game.random, 0, TURNS_BETWEEN_WARTIME_OFFERS) != 0 {
        return;
    }
    game.mercenaries_offered = wartime_soldiers_offered(game);
    let price = price_of_the_offer(game, LEAST_WARTIME_PRICE_OF_A_SOLDIER);
    let offer_line = line_naming_the_offer(game, UnitKind::REGULARS);
    put_the_offer(game, host, clock, controls, windows, price, &offer_line);
}

/// When the treasury holds the price, asks the player to pay for the soldiers offered, and
/// paid for, lands them.
fn put_the_offer(
    game: &mut Game,
    host: &mut impl LandingHost,
    clock: &mut dyn TickClock,
    controls: &mut Controls,
    windows: &mut LandingWindows,
    price: i16,
    offer_line: &[u8],
) {
    let gold = current_treasury(game);
    if i32::from(price) > gold {
        return;
    }
    let offering_power = game.header.mercenary_nation();
    popup_country(game, NATION_SLOT, CAPITAL_KEPT, offering_power);
    set_text_arg_i_1038_86cc(&mut game.message_arguments, PRICE_ARGUMENT, price);
    let offer_text = terminated_text(offer_line, 0, ROUTINE);
    set_name_slot_1038_8775(&mut game.message_arguments, OFFER_SLOT, offer_text);
    let answer = popm(
        game,
        host,
        controls,
        windows.report,
        OFFER_TEXT,
        OFFER_FIGURE,
        windows.fonts,
    );
    if answer != PAID {
        return;
    }
    set_current_treasury(game, gold.wrapping_sub(i32::from(price)));
    allied_invasion(game, host, clock, controls, windows, LANDING_OF_MERCENARIES);
}

/// Whether the power may offer the player mercenaries: it is the player's own, or at peace
/// with the player.
fn is_free_to_offer(game: &Game, power: i16) -> bool {
    let player = game.header.player_nation();
    power == player || get_treaty(&game.nations, &game.tribes, power, player) & PEACE_TERM != 0
}

/// One to three regulars, and then one more regular or one or two artillery.
fn soldiers_offered(game: &mut Game) -> [i16; FORCE_KINDS] {
    let mut soldiers = [0; FORCE_KINDS];
    soldiers[REGULARS] = rand_range(&mut game.random, FEWEST_REGULARS, MOST_REGULARS);
    if rand_range(&mut game.random, 0, 1) != 0 {
        soldiers[REGULARS] = soldiers[REGULARS].wrapping_add(1);
        return soldiers;
    }
    soldiers[ARTILLERY] = 1;
    if rand_range(&mut game.random, 0, 1) == 0 {
        soldiers[ARTILLERY] = soldiers[ARTILLERY].wrapping_add(1);
    }
    soldiers
}

/// Two regulars or more, and a cavalry or an artillery.
fn wartime_soldiers_offered(game: &mut Game) -> [i16; FORCE_KINDS] {
    let mut soldiers = [0; FORCE_KINDS];
    let difficulty = i16::from(game.header.difficulty());
    let most_regulars =
        (HIGHEST_DIFFICULTY.wrapping_sub(difficulty) >> 1).wrapping_add(FEWEST_WARTIME_REGULARS);
    soldiers[REGULARS] = rand_range(&mut game.random, FEWEST_WARTIME_REGULARS, most_regulars);
    if rand_range(&mut game.random, 0, 1) != 0 {
        soldiers[CAVALRY] = 1;
    } else {
        soldiers[ARTILLERY] = 1;
    }
    soldiers
}

fn price_of_the_offer(game: &mut Game, least_price_of_a_soldier: i16) -> i16 {
    let hundreds_by_chance = rand_range(&mut game.random, 0, MOST_HUNDREDS_ADDED_BY_CHANCE);
    let difficulty = i16::from(game.header.difficulty());
    let price_of_a_soldier = hundreds_by_chance
        .wrapping_mul(PRICE_OF_A_HUNDRED)
        .wrapping_add(difficulty.wrapping_mul(PRICE_OF_A_LEVEL_OF_DIFFICULTY))
        .wrapping_add(least_price_of_a_soldier);
    let soldiers = game.mercenaries_offered;
    let shares = soldiers[CAVALRY]
        .wrapping_add(soldiers[ARTILLERY])
        .wrapping_mul(SHARES_OF_A_MOUNTED_OR_ARTILLERY_SOLDIER)
        .wrapping_add(soldiers[REGULARS]);
    shares.wrapping_mul(price_of_a_soldier)
}

/// The soldiers offered as the player reads them, such as "2 Dragoons, 2 Artillery", with
/// the regulars named as units of `regulars_kind`.
fn line_naming_the_offer(game: &Game, regulars_kind: UnitKind) -> [u8; OFFER_LINE_BYTES] {
    let soldiers = game.mercenaries_offered;
    let mut line = [0; OFFER_LINE_BYTES];
    say_number(&mut line, soldiers[REGULARS]);
    space_string(&mut line);
    say_string(&mut line, &game.text_pool, kind_name(game, regulars_kind));
    if soldiers[CAVALRY] != 0 {
        comma_string(&mut line);
        say_string(
            &mut line,
            &game.text_pool,
            kind_name(game, UnitKind::CAVALRY),
        );
    }
    if soldiers[ARTILLERY] != 0 {
        comma_string(&mut line);
        if soldiers[ARTILLERY] > 1 {
            say_number(&mut line, soldiers[ARTILLERY]);
            space_string(&mut line);
        }
        say_string(
            &mut line,
            &game.text_pool,
            kind_name(game, UnitKind::ARTILLERY),
        );
    }
    line
}

fn kind_name(game: &Game, kind: UnitKind) -> i16 {
    let position = field_position::<UnitType>(i16::from(kind.0), unit_type::NAME_OFFSET);
    table_i16(&game.unit_types, position, ROUTINE)
}

fn current_treasury(game: &Game) -> i32 {
    let position = field_position::<Nation>(game.current.nation, GOLD_OFFSET);
    table_i32(&game.nations, position, ROUTINE)
}

fn set_current_treasury(game: &mut Game, gold: i32) {
    let position = field_position::<Nation>(game.current.nation, GOLD_OFFSET);
    write_table_i32(&mut game.nations, position, gold, ROUTINE);
}
