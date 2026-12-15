//! The declaration of independence: the player's colonies rise against the crown, a rival
//! power readies a force to come to their aid, and the other powers leave the game.

use crate::arithmetic::{min_int_1038_8680, shift_left_in_sixteen_bits};
use crate::control_chain::Controls;
use crate::crown_seizures::kill_offboard;
use crate::current::set_europe;
use crate::declaration_signing::declaration_of_independence;
use crate::defeat::intern;
use crate::diplomacy::{treaty_off, treaty_on, PEACE_TERM};
use crate::game::{Game, FORCE_KINDS};
use crate::host::{
    CdPlayer, Drawing, Resources, SoundPlayer, SystemControls, TickClock, WindowSystem,
};
use crate::independence::revolution_setup;
use crate::intervention::play_the_mood_of_war;
use crate::map_redraw::draw_map;
use crate::message_arguments::{set_name_slot_1038_8775, set_text_arg_i_1038_86cc};
use crate::named_lines::popup_country;
use crate::nation::{
    leader_name, Nation, NationControl, BELLS_OFFSET, EUROPEAN_NATION_COUNT, FLAGS_OFFSET,
    INDEPENDENT_FLAG, UNUSED_WORD_OFFSET,
};
use crate::popup_text::PopupFonts;
use crate::record::{field_position, table_byte_mut, write_table_i16};
use crate::succession::{conquest, powers_weakest_first};
use crate::text_dialogs::popm;
use crate::unit::UnitKind;
use crate::unit_table::UNIT_TABLE_CAPACITY;
use crate::unit_turn::end_unit_turn;
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "revolution";

const YEARS_IN_A_CENTURY: i16 = 100;
const NO_POWER: i16 = -1;

const REGULARS: usize = 0;
const CAVALRY: usize = 1;
const MEN_O_WAR: usize = 2;
const ARTILLERY: usize = 3;
/// The force is sized for the hardest level, less the level played.
const HARDEST_DIFFICULTY: i16 = 4;
const EXTRA_REGULARS: i16 = 4;
const COLONISTS_PER_REGULAR: i16 = 10;
const EXTRA_CAVALRY: i16 = 1;
const STRENGTH_PER_CAVALRY_SHIFT: u32 = 4;
const EXTRA_ARTILLERY: i16 = 3;
const MILITARY_POWER_PER_ARTILLERY_SHIFT: u32 = 5;
const EXTRA_MEN_O_WAR: i16 = 3;
const MOUNTED_OR_ARTILLERY_PER_SHIP: i16 = 2;
const TROOPS_PER_SHIP: i16 = 6;

/// A square's site byte has one bit per European power, from this bit up.
const FIRST_POWER_SITE_BIT: u16 = 0x10;

/// The terms the player's treaty with the crown gains, and the one it loses.
const TERMS_OF_THE_REBELLION: i16 = 0x22;

const LEADER_SLOT: i16 = 0;
const INDEPENDENCE_TEXT: &[u8] = b"INDEPENDENCE";
const INDEPENDENCE_FIGURE: i16 = 1;

/// Independence may be declared once half the player's colonists back it.
const SENTIMENT_NEEDED: i16 = 50;
const ALREADY_DECLARED_TEXT: &[u8] = b"ALREADYREVOLUTION";
const NO_REBELS_TEXT: &[u8] = b"NONETOOTORY";
const TOO_FEW_REBELS_TEXT: &[u8] = b"TOOTORY";
const DECLARE_TEXT: &[u8] = b"DECLARE";
const COMMAND_FIGURE: i16 = 1;
const SENTIMENT_ARGUMENT: i16 = 0;
const COUNTRY_SLOT: i16 = 0;
const CAPITAL_KEPT: i16 = 0;
/// The answer that declares independence.
const DECLARED: i16 = 2;

/// The original's `liberty_declared`: the command to declare independence. It is refused
/// once independence has been declared, and while fewer than half the player's colonists
/// back it, the player being told the share; otherwise the player is asked, and the answer
/// that declares it starts the revolution.
pub fn liberty_declared(
    game: &mut Game,
    host: &mut (impl Drawing
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) {
    let refusal = if game.header.is_independence_declared() {
        Some(ALREADY_DECLARED_TEXT)
    } else {
        refusal_for_too_few_rebels(game)
    };
    if let Some(refusal) = refusal {
        popm(game, host, controls, report, refusal, COMMAND_FIGURE, fonts);
        return;
    }
    let player = game.header.player_nation();
    popup_country(game, COUNTRY_SLOT, CAPITAL_KEPT, player);
    let answer = popm(
        game,
        host,
        controls,
        report,
        DECLARE_TEXT,
        COMMAND_FIGURE,
        fonts,
    );
    if answer == DECLARED {
        revolution(game, host, controls, report, fonts);
    }
}

/// The text that refuses the declaration while too few colonists back it, with the share
/// given where there are any.
fn refusal_for_too_few_rebels(game: &mut Game) -> Option<&'static [u8]> {
    let sentiment = game.header.rebel_sentiment();
    if sentiment >= SENTIMENT_NEEDED {
        return None;
    }
    if sentiment == 0 {
        return Some(NO_REBELS_TEXT);
    }
    set_text_arg_i_1038_86cc(&mut game.message_arguments, SENTIMENT_ARGUMENT, sentiment);
    Some(TOO_FEW_REBELS_TEXT)
}

/// The original's `revolution`: declares the player's independence. The year is kept, the
/// player's bells toward the next founding father are spent, and where the War of Spanish
/// Succession has not yet been fought it is fought now, its loser's number becoming the
/// crown's. The Declaration is signed. The weakest rival that is neither the player nor the
/// crown, unless one was named before, is to come to the rebels' aid with a force sized from
/// its strengths and the difficulty, and the next is kept as the mercenaries' power. Every
/// other power leaves the game, the player's units off the map are lost, the crown takes
/// the colour of its forces and claims the player's squares, and a computer player wages
/// its war. Once the player is told, the turns of the player's units end.
pub fn revolution(
    game: &mut Game,
    host: &mut (impl Drawing
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) {
    let player = game.header.player_nation();
    set_europe(game, player);
    keep_the_year_of_the_declaration(game);
    spend_the_bells_of_the_current_power(game);
    if game.header.mother_country() < 0 {
        conquest(game, host, controls, report, fonts);
    }
    play_the_mood_of_war(game, host);
    declaration_of_independence(game, host, controls);
    choose_the_allies(game);
    let force = intervention_force(game);
    game.header.set_intervention_forces(force);
    take_the_rivals_out_of_the_game(game);
    kill_offboard(
        game,
        host,
        controls,
        report,
        game.header.player_nation(),
        fonts,
    );
    revolution_setup(game);
    game.header.declare_independence();
    claim_the_players_squares_for_the_crown(game);
    let crown = game.header.mother_country();
    game.nation_texts[nation_index(crown)].set_control(NationControl::COMPUTER);
    treaty_on(
        &mut game.nations,
        &mut game.tribes,
        player,
        crown,
        TERMS_OF_THE_REBELLION,
    );
    treaty_off(
        &mut game.nations,
        &mut game.tribes,
        player,
        crown,
        PEACE_TERM,
    );
    draw_map(game, host, controls, report, true, fonts);
    let leader = leader_name(&game.nation_texts, player, ROUTINE);
    set_name_slot_1038_8775(&mut game.message_arguments, LEADER_SLOT, &leader);
    popm(
        game,
        host,
        controls,
        report,
        INDEPENDENCE_TEXT,
        INDEPENDENCE_FIGURE,
        fonts,
    );
    end_the_turns_of_the_players_units(game, player);
    clear_the_unused_word(game, player);
    clear_the_unused_word(game, crown);
    let crown_flags = field_position::<Nation>(crown, FLAGS_OFFSET);
    *table_byte_mut(&mut game.nations, crown_flags, ROUTINE) &= !INDEPENDENT_FLAG;
}

fn keep_the_year_of_the_declaration(game: &mut Game) {
    let year = game.header.year();
    game.header.set_declaration_year(
        (year / YEARS_IN_A_CENTURY) as i8,
        (year % YEARS_IN_A_CENTURY) as i8,
    );
}

fn spend_the_bells_of_the_current_power(game: &mut Game) {
    let bells = field_position::<Nation>(game.current.nation, BELLS_OFFSET);
    write_table_i16(&mut game.nations, bells, 0, ROUTINE);
}

/// The rivals are ranked as the succession ranks them, weakest first. Unless a power was
/// named before, the first that is neither the player nor the crown is to intervene; the
/// next is kept as the mercenaries' power. Powers are told apart by the low bytes of the
/// player's and the crown's numbers.
fn choose_the_allies(game: &mut Game) {
    let player = game.header.player_nation() as u8;
    let crown = game.header.mother_country() as u8;
    game.header.set_mercenary_nation(NO_POWER);
    for power in powers_weakest_first(game) {
        if game.header.mercenary_nation() >= 0 {
            break;
        }
        if power as u8 == player || power as u8 == crown {
            continue;
        }
        if game.header.intervention_nation() < 0 {
            game.header.set_intervention_nation(power);
        } else {
            game.header.set_mercenary_nation(power);
        }
    }
}

/// The intervening power's force: regulars for its colonists, cavalry for the attack of its
/// land units in the field, artillery for its military power and men-of-war for its
/// privateers and frigates, each
/// with more on easier levels, then halved, rounding up. The ships carry two cavalry and
/// two artillery each, and six soldiers in all.
fn intervention_force(game: &Game) -> [i16; FORCE_KINDS] {
    let intervening = nation_index(game.header.intervention_nation());
    let standings = &game.standings;
    let ease = HARDEST_DIFFICULTY.wrapping_sub(i16::from(game.header.difficulty()));
    let half_ease = ease >> 1;
    let tallies = &standings.unit_tallies[intervening];
    let ships = i16::from(tallies[usize::from(UnitKind::PRIVATEER.0)])
        + i16::from(tallies[usize::from(UnitKind::FRIGATE.0)]);
    let military_power = standings.military_powers[intervening].wrapping_add(1)
        >> MILITARY_POWER_PER_ARTILLERY_SHIFT;

    let mut force = [0; FORCE_KINDS];
    force[REGULARS] = ease
        .wrapping_add(i16::from(standings.populations[intervening]) / COLONISTS_PER_REGULAR)
        .wrapping_add(EXTRA_REGULARS);
    force[CAVALRY] = half_ease
        .wrapping_add(
            (i16::from(standings.field_attack_strengths[intervening]) + 1)
                >> STRENGTH_PER_CAVALRY_SHIFT,
        )
        .wrapping_add(EXTRA_CAVALRY);
    force[ARTILLERY] =
        (military_power as i16).wrapping_add(half_ease.wrapping_add(EXTRA_ARTILLERY));
    force[MEN_O_WAR] = half_ease.wrapping_add(ships).wrapping_add(EXTRA_MEN_O_WAR);
    let mut force = force.map(|count| count.wrapping_add(1) / 2);

    let mounted_or_artillery_room = force[MEN_O_WAR].wrapping_mul(MOUNTED_OR_ARTILLERY_PER_SHIP);
    force[ARTILLERY] = min_int_1038_8680(force[ARTILLERY], mounted_or_artillery_room);
    force[CAVALRY] = min_int_1038_8680(force[CAVALRY], mounted_or_artillery_room);
    let troop_room = force[MEN_O_WAR]
        .wrapping_mul(TROOPS_PER_SHIP)
        .wrapping_sub(force[ARTILLERY].wrapping_add(force[CAVALRY]));
    force[REGULARS] = min_int_1038_8680(force[REGULARS], troop_room);
    force
}

fn take_the_rivals_out_of_the_game(game: &mut Game) {
    for power in 0..i16::from(EUROPEAN_NATION_COUNT) {
        if game.header.player_nation() != power && game.header.mother_country() != power {
            intern(game, power);
        }
    }
}

/// Every square the player claims is claimed for the crown as well.
fn claim_the_players_squares_for_the_crown(game: &mut Game) {
    let player_bit = shift_left_in_sixteen_bits(FIRST_POWER_SITE_BIT, game.header.player_nation());
    let crown = game.header.mother_country();
    let crown_bit = shift_left_in_sixteen_bits(FIRST_POWER_SITE_BIT, crown) as u8;
    // BUG(1995) B8: the mask is the crown's number, not its bit, turned over.
    let cleared_mask = !(crown as u8);
    let square_count = square_count(game);
    for site in &mut game.map.sites[..square_count] {
        *site &= cleared_mask;
        if u16::from(*site) & player_bit != 0 {
            *site |= crown_bit;
        }
    }
}

fn square_count(game: &Game) -> usize {
    let size = game.map_size;
    if size.width <= 0 || size.height <= 0 {
        return 0;
    }
    let square_count = size.width as usize * size.height as usize;
    let plane_bytes = game.map.sites.len();
    assert!(
        square_count <= plane_bytes,
        "{ROUTINE} walks {square_count} squares of a site plane that holds {plane_bytes}"
    );
    square_count
}

/// Units are told apart by the low byte of the player's nation.
fn end_the_turns_of_the_players_units(game: &mut Game, player: i16) {
    let unit_count = game.header.unit_count();
    assert!(
        i32::from(unit_count) <= UNIT_TABLE_CAPACITY as i32,
        "{ROUTINE} would pass over {unit_count} units of a table that holds {UNIT_TABLE_CAPACITY}"
    );
    for unit in (0..unit_count).rev() {
        if game.units.records[unit as usize].owner_nation() == player as u8 {
            end_unit_turn(game, unit);
        }
    }
}

fn clear_the_unused_word(game: &mut Game, nation: i16) {
    let word = field_position::<Nation>(nation, UNUSED_WORD_OFFSET);
    write_table_i16(&mut game.nations, word, 0, ROUTINE);
}

/// Panics for a nation that is no European power, whose records the original would read
/// and write past.
fn nation_index(nation: i16) -> usize {
    assert!(
        (0..i16::from(EUROPEAN_NATION_COUNT)).contains(&nation),
        "{ROUTINE} reaches nation {nation} of tables that hold {EUROPEAN_NATION_COUNT}"
    );
    nation as usize
}
