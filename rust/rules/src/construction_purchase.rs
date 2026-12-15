//! Buying the rest of what a colony is building, from the colony screen.

use crate::arithmetic::max_int_1010_e632;
use crate::colony::{
    Colony, CONSTRUCTION_ITEM_OFFSET, HAMMERS_OFFSET, NATION_OFFSET, STOCK_OFFSET,
};
use crate::colony_facts::{
    get_production_class, get_production_cost, get_production_name, ProductionClass,
};
use crate::colony_screen_redraw::{colony_change_mode, ColonyScreenParts};
use crate::control_chain::Controls;
use crate::current::set_colony;
use crate::game::Game;
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::message_arguments::set_name_slot_1010_e658;
use crate::nation::{Nation, PRICES_OFFSET};
use crate::popup_text::PopupFonts;
use crate::record::{field_position, table_byte, table_i16, write_table_i16};
use crate::text_dialogs::popm;
use crate::treasury::{check_gold, subtract_gold};
use crate::window_caption::TitledWindow;
use crate::window_classes::ReportWindowParts;
use crate::window_system::msshow_control_1010_e574;

const ROUTINE: &str = "ColonyWin_colony_hammer_buy";

/// A window with no timer running keeps this in place of one.
pub const NO_TIMER: i16 = -1;
const TOOLS: usize = 14;
const STOCK_ENTRY_BYTES: usize = 2;
/// The bonus hammers follow the construction item and three bytes of buildings.
const BONUS_HAMMERS_OFFSET: usize = 152;
const PRICE_PER_HAMMER: i16 = 13;
/// Each tool costs this much more than the colony's power pays for tools in Europe.
const TOOLS_PRICE_MARKUP: i16 = 4;
/// An item nothing has been put into costs this many times as much.
const UNSTARTED_PRICE_FACTOR: i16 = 2;
const NO_SHORTFALL: i16 = 0;
const PRICE_ARGUMENT: usize = 0;
const TREASURY_ARGUMENT: usize = 1;
const ITEM_NAME_SLOT: i16 = 0;
const OFFER_TEXT: &[u8] = b"BUYME1";
const UNAFFORDABLE_TEXT: &[u8] = b"BUYME0";
const ADVISOR_FIGURE: i16 = 5;
const COMPLETE_IT: i16 = 2;
const NOT_BOUGHT: i16 = 0;
/// The colony screen's button for changing what is built, shown again before the purchase.
const CHANGE_BUTTON: usize = 1;

/// The original's `ColonyWin_colony_hammer_buy`: stops the colony screen's timer, shows its
/// button for changing what is built again, and offers to buy the hammers and tools the item the
/// screen's colony builds still needs. Bought, the item has all its hammers and the tools
/// short are added to the stock, the treasury pays and the screen is drawn again. The offer
/// is not made again while one is open.
#[allow(clippy::too_many_arguments)]
pub fn colony_win_colony_hammer_buy(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    parts: ColonyScreenParts,
    title: TitledWindow,
    timer: &mut i16,
    fonts: PopupFonts,
) {
    if *timer != NO_TIMER {
        host.reset_timer(*timer);
        *timer = NO_TIMER;
    }
    msshow_control_1010_e574(host, parts.building_buttons[CHANGE_BUTTON]);
    if game.is_buying_construction {
        return;
    }
    game.is_buying_construction = true;
    let colony = parts.window.colony;
    set_colony(game, colony);
    if let Some(purchase) = purchase_offered(game, colony) {
        let answer = offer_purchase(game, host, controls, report, colony, &purchase, fonts);
        if answer == COMPLETE_IT {
            buy(game, colony, &purchase);
            colony_change_mode(game, host, controls, report, parts, title, fonts);
        }
    }
    game.is_buying_construction = false;
}

/// The original's `ColonyHammerBuy`: the colony screen's Buy button, which makes the offer
/// on the game's colony screen.
#[allow(clippy::too_many_arguments)]
pub fn colony_hammer_buy(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    parts: ColonyScreenParts,
    title: TitledWindow,
    timer: &mut i16,
    fonts: PopupFonts,
) {
    colony_win_colony_hammer_buy(game, host, controls, report, parts, title, timer, fonts);
}

/// What completing the item takes: its hammers and tools, the tools the stock is short of,
/// and the price.
struct Purchase {
    hammers_needed: i16,
    tools_needed: i16,
    tools_short: i16,
    price: i16,
}

/// The purchase, or none for an item that is nothing or that wants nothing more.
fn purchase_offered(game: &Game, colony: i16) -> Option<Purchase> {
    let item = i16::from(colony_byte(game, colony, CONSTRUCTION_ITEM_OFFSET) as i8);
    let production = get_production_class(item);
    let cost = get_production_cost(game, item);
    let tools_short = max_int_1010_e632(
        NO_SHORTFALL,
        cost.tools
            .wrapping_sub(colony_word(game, colony, tools_offset())),
    );
    if production.class == ProductionClass::Nothing {
        return None;
    }
    let hammers = colony_word(game, colony, HAMMERS_OFFSET);
    let hammers_short = max_int_1010_e632(NO_SHORTFALL, cost.hammers.wrapping_sub(hammers));
    if hammers_short <= NO_SHORTFALL && tools_short == NO_SHORTFALL {
        return None;
    }
    let mut price = hammers_short.wrapping_mul(PRICE_PER_HAMMER);
    if tools_short != NO_SHORTFALL {
        let tool_price = tools_price(game, colony).wrapping_add(TOOLS_PRICE_MARKUP);
        price = price.wrapping_add(tool_price.wrapping_mul(tools_short));
    }
    if hammers == 0 {
        price = price.wrapping_mul(UNSTARTED_PRICE_FACTOR);
    }
    Some(Purchase {
        hammers_needed: cost.hammers,
        tools_needed: cost.tools,
        tools_short,
        price,
    })
}

/// The offer, named and priced, with the treasury; one the treasury cannot pay for is only
/// shown, and answered as declined.
fn offer_purchase(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    colony: i16,
    purchase: &Purchase,
    fonts: PopupFonts,
) -> i16 {
    let item = i16::from(colony_byte(game, colony, CONSTRUCTION_ITEM_OFFSET) as i8);
    let name = get_production_name(game, item).to_vec();
    set_name_slot_1010_e658(&mut game.message_arguments, ITEM_NAME_SLOT, &name);
    let nation = i16::from(colony_byte(game, colony, NATION_OFFSET));
    let price = i32::from(purchase.price);
    game.message_arguments.numbers[PRICE_ARGUMENT] = price;
    game.message_arguments.numbers[TREASURY_ARGUMENT] = check_gold(&game.nations, nation);
    if check_gold(&game.nations, nation) >= price {
        return popm(
            game,
            host,
            controls,
            report,
            OFFER_TEXT,
            ADVISOR_FIGURE,
            fonts,
        );
    }
    popm(
        game,
        host,
        controls,
        report,
        UNAFFORDABLE_TEXT,
        ADVISOR_FIGURE,
        fonts,
    );
    NOT_BOUGHT
}

fn buy(game: &mut Game, colony: i16, purchase: &Purchase) {
    let hammers = colony_word(game, colony, HAMMERS_OFFSET);
    let hammers_bought = purchase.hammers_needed.wrapping_sub(hammers);
    if hammers_bought > 0 {
        let bonus = colony_word(game, colony, BONUS_HAMMERS_OFFSET);
        set_colony_word(
            game,
            colony,
            BONUS_HAMMERS_OFFSET,
            bonus.wrapping_add(hammers_bought),
        );
    }
    set_colony_word(game, colony, HAMMERS_OFFSET, purchase.hammers_needed);
    let nation = i16::from(colony_byte(game, colony, NATION_OFFSET));
    subtract_gold(&mut game.nations, nation, i32::from(purchase.price));
    if purchase.tools_needed != 0 {
        let tools = colony_word(game, colony, tools_offset());
        set_colony_word(
            game,
            colony,
            tools_offset(),
            tools.wrapping_add(purchase.tools_short),
        );
    }
}

fn tools_offset() -> usize {
    STOCK_OFFSET + TOOLS * STOCK_ENTRY_BYTES
}

/// What the colony's power pays for a tool in Europe, a signed byte.
fn tools_price(game: &Game, colony: i16) -> i16 {
    let nation = i16::from(colony_byte(game, colony, NATION_OFFSET));
    let position = field_position::<Nation>(nation, PRICES_OFFSET) + TOOLS as i32;
    i16::from(table_byte(&game.nations, position, ROUTINE) as i8)
}

fn colony_byte(game: &Game, colony: i16, offset: usize) -> u8 {
    table_byte(
        &game.colonies,
        field_position::<Colony>(colony, offset),
        ROUTINE,
    )
}

fn colony_word(game: &Game, colony: i16, offset: usize) -> i16 {
    table_i16(
        &game.colonies,
        field_position::<Colony>(colony, offset),
        ROUTINE,
    )
}

fn set_colony_word(game: &mut Game, colony: i16, offset: usize, value: i16) {
    let position = field_position::<Colony>(colony, offset);
    write_table_i16(&mut game.colonies, position, value, ROUTINE);
}
