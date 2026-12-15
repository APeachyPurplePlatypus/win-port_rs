//! The Europe docks' menu for a unit: its orders, and the muskets, tools and horses it can
//! be given or rid of.

use crate::colonist::{CONVERT, MISSIONARY};
use crate::control_chain::Controls;
use crate::current::boycott;
use crate::europe_trade::{traffic_from_europe, traffic_to_europe};
use crate::game::Game;
use crate::host::{
    CdPlayer, Drawing, Resources, SoundPlayer, SystemControls, TickClock, WindowSystem,
};
use crate::icon::unit_icon;
use crate::market::{europe_ask_price, europe_bid_price};
use crate::message_arguments::{expand_text_template, set_text_arg_i_1048_db6a};
use crate::nation::{Nation, GOLD_OFFSET};
use crate::numbered_units::nth_land_unit;
use crate::popup::Popup;
use crate::popup_closing::popup_dtor;
use crate::popup_lists::{popup_grey, popup_item, popup_sprite};
use crate::popup_making::popup_ctor;
use crate::popup_running::popup_run_thunk_1048_de13;
use crate::popup_sizing::{icon_sprite_pointer, HAS_A_CANCEL_BUTTON, UNIT_MENU_FLAG};
use crate::popup_text::PopupFonts;
use crate::record::{field_position, write_table_i32};
use crate::sound::sound_play;
use crate::stack_order::move_to_top;
use crate::text::{terminated_text, TERMINATOR};
use crate::text_dialogs::text_plain_step_1048_de5f;
use crate::text_reader::{text_get, text_open, READER_BUFFER_BYTES};
use crate::treasury::check_gold;
use crate::unit::{Orders, Unit, UnitKind};
use crate::window_classes::ReportWindowParts;

const ROUTINE: &str = "europe_click_unit";
const OUTFITTING_POPUP_BYTES: u16 = 0x800;
const HEADING_TEXT: &[u8] = b"EUROPEARM";
const LINES_TEXT: &[u8] = b"ARMOPTIONS";
const PLAIN_HEADING: i16 = 0;
const PICTURE_ID: i16 = 0;
/// What the popup gives for a line: one more than its id.
const ANSWER_ABOVE_ID: i16 = 1;
const SOUND_OF_ARMING: u16 = 0x58;
const SOUND_OF_HORSES: u16 = 0x5c;
const SOUND_OF_ORDINATION: u16 = 0x8024;
/// What a unit given tools carries of them.
const TOOLS_GIVEN: u8 = 100;

/// Goods a unit is outfitted with, and how many of them it takes.
#[derive(Clone, Copy)]
struct Equipment {
    goods: i16,
    amount: i16,
}

const MUSKETS: Equipment = Equipment {
    goods: 15,
    amount: 50,
};
const TOOLS: Equipment = Equipment {
    goods: 14,
    amount: 100,
};
const HORSES: Equipment = Equipment {
    goods: 8,
    amount: 50,
};

/// What a unit's worth of equipment costs bought in Europe and fetches sold there, in the
/// game's 16-bit arithmetic.
#[derive(Clone, Copy)]
struct Prices {
    bought: i16,
    sold: i16,
}

fn prices_of(game: &Game, equipment: Equipment) -> Prices {
    Prices {
        bought: europe_ask_price(game, equipment.goods).wrapping_mul(equipment.amount),
        sold: europe_bid_price(game, equipment.goods).wrapping_mul(equipment.amount),
    }
}

/// The menu's lines, numbered as `ARMOPTIONS` holds them; each number is also the line's id.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Line {
    Activate = 1,
    Sentry,
    MoveToFront,
    Arm,
    Disarm,
    GiveTools,
    TakeTools,
    GiveHorses,
    TakeHorses,
    Ordain,
    Unordain,
    NoChanges,
}

const LINES: [Line; 12] = [
    Line::Activate,
    Line::Sentry,
    Line::MoveToFront,
    Line::Arm,
    Line::Disarm,
    Line::GiveTools,
    Line::TakeTools,
    Line::GiveHorses,
    Line::TakeHorses,
    Line::Ordain,
    Line::Unordain,
    Line::NoChanges,
];

/// The prices of the three kinds of equipment.
struct Outfitting {
    muskets: Prices,
    tools: Prices,
    horses: Prices,
}

/// The original's `europe_click_unit`: offers a person, for the unit picked on the docks,
/// the orders and equipment that apply to it, greying what the power cannot afford, and
/// carries out the line taken: the unit changes kind, the gold is paid or received and the
/// market records the trade.
pub fn europe_click_unit(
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
    let mut popup = Popup::default();
    popup_ctor(
        host,
        &mut popup,
        OUTFITTING_POPUP_BYTES,
        fonts.normal,
        &game.control_look,
    );
    let picked = game.europe_land_picked;
    let unit_index = nth_land_unit(game, host, controls, report, picked, fonts);
    if unit_index >= 0 {
        let outfitting = Outfitting {
            muskets: prices_of(game, MUSKETS),
            tools: prices_of(game, TOOLS),
            horses: prices_of(game, HORSES),
        };
        let answer = ask_for_a_line(
            game,
            host,
            controls,
            report,
            &mut popup,
            unit_index,
            &outfitting,
            fonts,
        );
        let line = LINES
            .into_iter()
            .find(|&line| line as i16 == answer.wrapping_sub(ANSWER_ABOVE_ID));
        if let Some(line) = line {
            carry_out(
                game,
                host,
                controls,
                report,
                unit_index,
                line,
                &outfitting,
                fonts,
            );
        }
    }
    popup_dtor(game, host, controls, report, &mut popup, fonts.normal);
}

#[allow(clippy::too_many_arguments)]
fn ask_for_a_line(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    popup: &mut Popup,
    unit_index: i16,
    outfitting: &Outfitting,
    fonts: PopupFonts,
) -> i16 {
    let unit = *unit_record(game, unit_index);
    let kind = unit.kind();
    text_plain_step_1048_de5f(
        game,
        host,
        controls,
        report,
        popup,
        HEADING_TEXT,
        PLAIN_HEADING,
        fonts,
    );
    let muskets_price = match carries_muskets(kind) {
        true => outfitting.muskets.sold,
        false => outfitting.muskets.bought,
    };
    let tools_price = match kind == UnitKind::PIONEERS {
        true => outfitting.tools.sold,
        false => outfitting.tools.bought,
    };
    let horses_price = match carries_horses(kind) {
        true => outfitting.horses.sold,
        false => outfitting.horses.bought,
    };
    let arguments = &mut game.message_arguments;
    set_text_arg_i_1048_db6a(arguments, 0, muskets_price);
    set_text_arg_i_1048_db6a(arguments, 1, tools_price);
    set_text_arg_i_1048_db6a(arguments, 2, horses_price);
    popup.flags |= HAS_A_CANCEL_BUTTON;
    popup.flags |= UNIT_MENU_FLAG;
    // The original gives up where this answers anything but nought, which it never does.
    text_open(&mut game.text_reader, host, Some(LINES_TEXT));
    let picture = icon_sprite_pointer(unit_icon(game, unit_index));
    popup_sprite(host, popup, picture, PICTURE_ID, None);
    let font = popup.font;
    let gold = check_gold(&game.nations, game.current.nation);
    for line in LINES {
        let text = next_line_text(game);
        if !is_offered(game, unit, line) {
            continue;
        }
        let id = line as i16;
        popup_item(host, popup, &font, terminated_text(&text, 0, ROUTINE), id);
        let price = price_of_buying(line, outfitting);
        if price != 0 && i32::from(price) > gold {
            popup_grey(popup, id, 1);
        }
    }
    popup_run_thunk_1048_de13(game, host, controls, popup, report)
}

fn next_line_text(game: &mut Game) -> [u8; READER_BUFFER_BYTES] {
    text_get(&mut game.text_reader);
    let mut template = game.text_reader.line;
    let mut text = [TERMINATOR; READER_BUFFER_BYTES];
    expand_text_template(game, &mut template, &mut text);
    game.text_reader.line = template;
    text
}

fn carries_muskets(kind: UnitKind) -> bool {
    kind == UnitKind::SOLDIERS || kind == UnitKind::DRAGOONS
}

fn carries_horses(kind: UnitKind) -> bool {
    kind == UnitKind::SCOUTS || kind == UnitKind::DRAGOONS
}

fn is_offered(game: &Game, unit: Unit, line: Line) -> bool {
    let kind = unit.kind();
    let is_convert = i16::from(unit.specialty().0) == CONVERT;
    match line {
        Line::Activate => unit.orders() == Orders::SENTRY,
        Line::Sentry => unit.orders() != Orders::SENTRY,
        Line::MoveToFront => game.europe_land_picked > 0,
        Line::Arm => {
            let can_carry = kind == UnitKind::COLONISTS || kind == UnitKind::SCOUTS;
            can_carry && !is_convert && !boycott(game, MUSKETS.goods)
        }
        Line::Disarm => carries_muskets(kind) && !boycott(game, MUSKETS.goods),
        Line::GiveTools => {
            kind == UnitKind::COLONISTS && !is_convert && !boycott(game, TOOLS.goods)
        }
        Line::TakeTools => kind == UnitKind::PIONEERS && !boycott(game, TOOLS.goods),
        Line::GiveHorses => {
            let can_ride = kind == UnitKind::COLONISTS || kind == UnitKind::SOLDIERS;
            can_ride && !is_convert && !boycott(game, HORSES.goods)
        }
        Line::TakeHorses => carries_horses(kind) && !boycott(game, HORSES.goods),
        Line::Ordain => kind == UnitKind::COLONISTS && !is_convert,
        Line::Unordain => {
            kind == UnitKind::MISSIONARIES && i16::from(unit.specialty().0) != MISSIONARY
        }
        Line::NoChanges => true,
    }
}

/// What taking a line costs, for the lines greyed when the power cannot afford them;
/// nought for the others.
fn price_of_buying(line: Line, outfitting: &Outfitting) -> i16 {
    match line {
        Line::Arm => outfitting.muskets.bought,
        Line::GiveTools => outfitting.tools.bought,
        Line::GiveHorses => outfitting.horses.bought,
        _ => 0,
    }
}

#[allow(clippy::too_many_arguments)]
fn carry_out(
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
    unit_index: i16,
    line: Line,
    outfitting: &Outfitting,
    fonts: PopupFonts,
) {
    let kind = unit_record(game, unit_index).kind();
    match line {
        Line::Activate => unit_record_mut(game, unit_index).set_orders(Orders::NONE),
        Line::Sentry => unit_record_mut(game, unit_index).set_orders(Orders::SENTRY),
        Line::MoveToFront => {
            move_to_top(game, host, controls, report, unit_index, fonts);
            game.europe_land_picked = 0;
        }
        Line::Arm => {
            sound_play(game, host, SOUND_OF_ARMING);
            let armed = match kind == UnitKind::SCOUTS {
                true => UnitKind::DRAGOONS,
                false => UnitKind::SOLDIERS,
            };
            unit_record_mut(game, unit_index).set_kind(armed);
            pay(game, outfitting.muskets.bought);
            traffic_from_europe(game, MUSKETS.goods, MUSKETS.amount);
        }
        Line::Disarm => {
            let disarmed = match kind == UnitKind::DRAGOONS {
                true => UnitKind::SCOUTS,
                false => UnitKind::COLONISTS,
            };
            unit_record_mut(game, unit_index).set_kind(disarmed);
            receive(game, outfitting.muskets.sold);
            traffic_to_europe(game, MUSKETS.goods, MUSKETS.amount);
        }
        Line::GiveTools => {
            let unit = unit_record_mut(game, unit_index);
            unit.set_kind(UnitKind::PIONEERS);
            unit.set_tools(TOOLS_GIVEN);
            pay(game, outfitting.tools.bought);
            traffic_from_europe(game, TOOLS.goods, TOOLS.amount);
        }
        Line::TakeTools => {
            unit_record_mut(game, unit_index).set_kind(UnitKind::COLONISTS);
            receive(game, outfitting.tools.sold);
            traffic_to_europe(game, TOOLS.goods, TOOLS.amount);
        }
        Line::GiveHorses => {
            let mounted = match kind == UnitKind::SOLDIERS {
                true => UnitKind::DRAGOONS,
                false => UnitKind::SCOUTS,
            };
            unit_record_mut(game, unit_index).set_kind(mounted);
            sound_play(game, host, SOUND_OF_HORSES);
            traffic_from_europe(game, HORSES.goods, HORSES.amount);
            pay(game, outfitting.horses.bought);
        }
        Line::TakeHorses => {
            let dismounted = match kind == UnitKind::DRAGOONS {
                true => UnitKind::SOLDIERS,
                false => UnitKind::COLONISTS,
            };
            unit_record_mut(game, unit_index).set_kind(dismounted);
            receive(game, outfitting.horses.sold);
            traffic_to_europe(game, HORSES.goods, HORSES.amount);
        }
        Line::Ordain => {
            unit_record_mut(game, unit_index).set_kind(UnitKind::MISSIONARIES);
            sound_play(game, host, SOUND_OF_ORDINATION);
        }
        Line::Unordain => unit_record_mut(game, unit_index).set_kind(UnitKind::COLONISTS),
        Line::NoChanges => {}
    }
}

fn pay(game: &mut Game, price: i16) {
    change_gold(game, |gold| gold.wrapping_sub(i32::from(price)));
}

fn receive(game: &mut Game, price: i16) {
    change_gold(game, |gold| gold.wrapping_add(i32::from(price)));
}

fn change_gold(game: &mut Game, change: impl FnOnce(i32) -> i32) {
    let nation = game.current.nation;
    let gold = change(check_gold(&game.nations, nation));
    let position = field_position::<Nation>(nation, GOLD_OFFSET);
    write_table_i32(&mut game.nations, position, gold, ROUTINE);
}

fn unit_record(game: &Game, unit_index: i16) -> &Unit {
    usize::try_from(unit_index)
        .ok()
        .and_then(|index| game.units.records.get(index))
        .unwrap_or_else(|| panic!("{ROUTINE} reads unit {unit_index}, outside the unit table"))
}

fn unit_record_mut(game: &mut Game, unit_index: i16) -> &mut Unit {
    usize::try_from(unit_index)
        .ok()
        .and_then(|index| game.units.records.get_mut(index))
        .unwrap_or_else(|| panic!("{ROUTINE} writes unit {unit_index}, outside the unit table"))
}
