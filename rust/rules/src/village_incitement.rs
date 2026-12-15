//! A missionary paying a tribe to go to war with another European power.

use crate::arithmetic::{max_int_1030_ead6, max_long_1030_ec52};
use crate::control_chain::Controls;
use crate::current::set_village;
use crate::diplomacy::get_treaty;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::message_arguments::{popup_say, set_text_arg_l_1030_ec2f};
use crate::nation::{is_played_by_a_person, Nation, GOLD_OFFSET};
use crate::nation_words::{get_adjective, get_name};
use crate::popup::Popup;
use crate::popup_closing::popup_dtor;
use crate::popup_lists::popup_item;
use crate::popup_making::popup_ctor;
use crate::popup_running::popup_run_thunk_1030_ebe7;
use crate::popup_text::PopupFonts;
use crate::record::{field_position, write_table_i32};
use crate::text::strings;
use crate::text_dialogs::{popi, popm, show_plain_dialog_1030_ebb7};
use crate::treasury::check_gold;
use crate::tribe::pissed;
use crate::tribe_alarm::piss_off;
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "tribe_incite";
const POPUP_BYTES: u16 = 0x800;
const PLAIN_DIALOG: i16 = 0;
const FRANCE: i16 = 1;
const MISSIONARY: i8 = 24;
const MISSION_NATION_MASK: i8 = 0x0f;
const MISSION_EXPERT: i8 = 0x10;
const EUROPEAN_POWERS: i16 = 4;
/// The treaty bit that says the tribe has met the power.
const HAS_MET: i16 = 0x20;
/// From this anger on the tribe is already at war with the power.
const ANGER_OF_WAR: i16 = 75;
/// What the tribe's anger at the inciting power is raised by before it scales the price.
const ANGER_PRICE_BASE: i16 = 75;
const PRICE_PER_MISSION: i32 = 250;
const PRICE_PER_EXPERT_MISSION: i32 = 1000;
const PRICE_OFF_FOR_A_MISSIONARY: i32 = 1500;
const PRICE_OFF_AT_A_CAPITAL: i32 = 500;
const LEAST_PRICE: i32 = 500;
/// A menu item's answer is its power's number and this.
const MENU_ANSWER_ABOVE_POWER: i16 = 2;
const WAR_ALARM: i16 = 100;
const WAR_MESSAGE_FIGURE: i16 = 1;
const CHOOSING_TARGET: &[u8] = b"INDIANWARPATH";
const STATING_PRICE: &[u8] = b"INDIANWARPATH2";
const NOT_MET: &[u8] = b"NOCONTACT";
const CANNOT_PAY: &[u8] = b"UNFORTUNATE";
const ALREADY_AT_WAR: &[u8] = b"ALREADYSMITE";
const WAR_DECLARED: &[u8] = b"INDIANWARFARE";
const ACCEPTED: i16 = 1;

/// The original's `tribe_incite`: a power's missionary offers the current tribe gold to go
/// to war with another power. The price grows with the tribe's strength, its muskets and
/// herds, its settlements and its anger at the inciting power, and falls with the power's
/// missions among it, a trained missionary and a capital, to 500 at least. A person picks
/// the target, the Crown once independence is declared, and agrees to the price; the
/// computer always targets the player. The tribe must have met the target, not already be
/// at war with it, and the power must have the gold. Then the war is announced, the tribe's
/// alarm at the target rises by 100 and the price is paid.
#[allow(clippy::too_many_arguments)]
pub fn tribe_incite(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    unit_index: i16,
    nation: i16,
    tribe_nation: i16,
    fonts: PopupFonts,
) {
    let mut popup = Popup::default();
    popup_ctor(
        host,
        &mut popup,
        POPUP_BYTES,
        fonts.normal,
        &game.control_look,
    );
    let price = price_of_war(game, unit_index, nation, tribe_nation);
    let target = if is_played_by_a_person(&game.nation_texts, nation, ROUTINE) {
        agreed_target(
            game,
            host,
            controls,
            report,
            &mut popup,
            nation,
            tribe_nation,
            price,
            fonts,
        )
    } else {
        target_of_the_computer(game, nation, tribe_nation, price)
    };
    if let Some(target) = target {
        declare_the_war(
            game,
            host,
            controls,
            report,
            nation,
            tribe_nation,
            target,
            price,
            fonts,
        );
    }
    popup_dtor(game, host, controls, report, &mut popup, fonts.normal);
}

fn price_of_war(game: &mut Game, unit_index: i16, nation: i16, tribe_nation: i16) -> i32 {
    let tribe = game.current.tribe_requested;
    let tribe_record = game.tribes[game.current.tribe_record];
    let settlements = i16::from(game.tribe_settlement_counts[tribe as usize]);
    let strength = i16::from(game.tribe_strengths[tribe as usize] >> 3);
    let mut price = i32::from(strength.wrapping_sub(settlements).wrapping_mul(2));
    price = price.wrapping_add(i32::from(i16::from(tribe_record.muskets()) * 2));
    price = price.wrapping_add(i32::from(i16::from(tribe_record.horse_herds()) * 2));
    price = price.wrapping_add(i32::from(settlements << 3));
    let anger = pissed(&game.tribes, tribe, nation).wrapping_add(ANGER_PRICE_BASE);
    price = i32::from(anger).wrapping_mul(price);
    if nation == FRANCE {
        price = price.wrapping_mul(2) / 3;
    }
    price = price.wrapping_sub(missions_discount(game, nation, tribe_nation));
    let is_missionary = game.units.records[unit_index as usize].specialty().0 == MISSIONARY;
    if is_missionary {
        price = price.wrapping_sub(PRICE_OFF_FOR_A_MISSIONARY);
    }
    if game.settlements[game.current.settlement_record].is_capital() {
        price = price.wrapping_sub(PRICE_OFF_AT_A_CAPITAL);
    }
    max_long_1030_ec52(LEAST_PRICE, price)
}

/// What the power's missions among the tribe take off the price: an expert one more than an
/// ordinary one, twice as much at a capital.
fn missions_discount(game: &mut Game, nation: i16, tribe_nation: i16) -> i32 {
    let saved_settlement = game.current.settlement_requested;
    let mut discount: i32 = 0;
    for settlement_index in 0..game.header.settlement_count() {
        set_village(game, settlement_index);
        let settlement = game.settlements[game.current.settlement_record];
        if settlement.owner() != tribe_nation as u8 {
            continue;
        }
        if i16::from(settlement.mission() & MISSION_NATION_MASK) != nation {
            continue;
        }
        let mut mission_discount = if settlement.mission() & MISSION_EXPERT != 0 {
            PRICE_PER_EXPERT_MISSION
        } else {
            PRICE_PER_MISSION
        };
        if settlement.is_capital() {
            mission_discount <<= 1;
        }
        discount = discount.wrapping_add(mission_discount);
    }
    set_village(game, saved_settlement);
    discount
}

/// The target a person picks and pays for, if the tribe will go to war with it.
#[allow(clippy::too_many_arguments)]
fn agreed_target(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    popup: &mut Popup,
    nation: i16,
    tribe_nation: i16,
    price: i32,
    fonts: PopupFonts,
) -> Option<i16> {
    let tribe = game.current.tribe_requested;
    let target = if game.header.is_independence_declared() {
        game.header.mother_country()
    } else {
        chosen_target(
            game,
            host,
            controls,
            report,
            popup,
            nation,
            tribe_nation,
            fonts,
        )
    };
    if !has_met(game, tribe_nation, target) {
        popup_say(game, 0, get_name(game, target));
        popi(game, host, controls, report, NOT_MET, tribe, fonts);
        return None;
    }
    popup_say(game, 0, get_adjective(game, target));
    set_text_arg_l_1030_ec2f(&mut game.message_arguments, 0, price);
    if popi(game, host, controls, report, STATING_PRICE, tribe, fonts) != ACCEPTED {
        return None;
    }
    if check_gold(&game.nations, nation) < price {
        popi(game, host, controls, report, CANNOT_PAY, tribe, fonts);
        return None;
    }
    if pissed(&game.tribes, tribe, target) >= ANGER_OF_WAR {
        popup_say(game, 0, get_name(game, target));
        popi(game, host, controls, report, ALREADY_AT_WAR, tribe, fonts);
        return None;
    }
    Some(target)
}

/// The power a person picks from a menu of the others, the Crown left out.
#[allow(clippy::too_many_arguments)]
fn chosen_target(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    popup: &mut Popup,
    nation: i16,
    tribe_nation: i16,
    fonts: PopupFonts,
) -> i16 {
    game.popup_tribe = game.current.tribe_requested;
    popup_say(game, 0, get_adjective(game, tribe_nation));
    show_plain_dialog_1030_ebb7(
        game,
        host,
        controls,
        report,
        popup,
        CHOOSING_TARGET,
        PLAIN_DIALOG,
        fonts,
    );
    let font = popup.font;
    for power in 0..EUROPEAN_POWERS {
        if power == nation || power == game.header.mother_country() {
            continue;
        }
        let name = strings(&game.text_pool, get_name(game, power)).to_vec();
        popup_item(host, popup, &font, &name, power + 1);
    }
    let answer = popup_run_thunk_1030_ebe7(game, host, controls, popup, report);
    let target = max_int_1030_ead6(1, answer).wrapping_sub(MENU_ANSWER_ABOVE_POWER);
    // BUG(1995) B121: a dismissed menu makes the target power -1, whose treaty and name the
    // original reads from before their tables.
    assert!(
        target >= 0,
        "{ROUTINE}: the menu of powers was dismissed, and the original goes on with power {target}"
    );
    target
}

/// The player, if the tribe has met them, is not at war with them, and the power can pay.
fn target_of_the_computer(game: &Game, nation: i16, tribe_nation: i16, price: i32) -> Option<i16> {
    let target = game.header.player_nation();
    let tribe = game.current.tribe_requested;
    let will_go_to_war = has_met(game, tribe_nation, target)
        && pissed(&game.tribes, tribe, target) < ANGER_OF_WAR
        && check_gold(&game.nations, nation) >= price;
    will_go_to_war.then_some(target)
}

fn has_met(game: &Game, tribe_nation: i16, target: i16) -> bool {
    get_treaty(&game.nations, &game.tribes, tribe_nation, target) & HAS_MET != 0
}

#[allow(clippy::too_many_arguments)]
fn declare_the_war(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    nation: i16,
    tribe_nation: i16,
    target: i16,
    price: i32,
    fonts: PopupFonts,
) {
    popup_say(game, 0, get_adjective(game, tribe_nation));
    popup_say(game, 1, get_adjective(game, nation));
    popup_say(game, 2, get_name(game, tribe_nation));
    popup_say(game, 3, get_adjective(game, target));
    popm(
        game,
        host,
        controls,
        report,
        WAR_DECLARED,
        WAR_MESSAGE_FIGURE,
        fonts,
    );
    let tribe = game.current.tribe_requested;
    piss_off(
        game, host, controls, report, tribe, target, WAR_ALARM, fonts,
    );
    let gold = check_gold(&game.nations, nation).wrapping_sub(price);
    let position = field_position::<Nation>(nation, GOLD_OFFSET);
    write_table_i32(&mut game.nations, position, gold, ROUTINE);
}
