//! One of the current colony's people moved to a new job on the colony screen: the advisor's
//! objections, a tribe's claim on the land to be worked, and the move.

use crate::colonist::{
    Specialty, COLONIST, MISSIONARY, NAME_OFFSET as SPECIALTY_NAME_OFFSET, PREACHER,
};
use crate::colony;
use crate::colony_facts::has_building;
use crate::colony_fields::set_indian;
use crate::colony_people::{get_job, get_specialty};
use crate::control_chain::Controls;
use crate::current::set_tribe;
use crate::diplomacy::{get_treaty, PEACE_TERM};
use crate::game::Game;
use crate::host::{
    CdPlayer, Drawing, Resources, SoundPlayer, SystemControls, TickClock, WindowSystem,
};
use crate::job_objections::{
    job_change_legal, COLLEGE_FULL, COLLEGE_NEEDED, COLONY_ABANDONED, COLONY_FULL, MORE_THAN_THREE,
    NOTHING_TO_TEACH, NO_DOCKS, NO_OBJECTION, SCHOOLHOUSE_FULL, STOCKADE_KEPT, UNDER_SIEGE,
    UNIVERSITY_FULL, UNIVERSITY_NEEDED,
};
use crate::job_setting::set_job;
use crate::land_taking::pick_up_colonist;
use crate::message_arguments::{popup_say, set_name_slot_1010_e658, set_text_arg_i_1010_ebb0};
use crate::nation_words::get_adjective;
use crate::nearest::find_close_village;
use crate::popup::Popup;
use crate::popup_closing::popup_dtor;
use crate::popup_lists::popup_grey;
use crate::popup_making::popup_ctor;
use crate::popup_running::popup_run_thunk_1010_e4b1;
use crate::popup_text::PopupFonts;
use crate::record::{field_position, table_i16};
use crate::sound::sound_play;
use crate::text::terminated_text;
use crate::text_dialogs::{popi, popm, show_plain_dialog_1010_ec06};
use crate::treasury::{check_gold, subtract_gold};
use crate::tribe::LAND_SALES_OFFSET;
use crate::village::village_bribe;
use crate::window_classes::ReportWindowParts;
use crate::window_ref::Screen;
use crate::window_system::{win_disable_1010_e459, win_enable_1010_e4d4};

const ROUTINE: &str = "try_to_set_job";

/// What the original gives back: nought when the person was moved.
const MOVED: i16 = 0;
const NOT_MOVED: i16 = 1;

/// The figures the advisor's messages are framed with.
const ADVISOR_FIGURE: i16 = 5;
const HARBOUR_FIGURE: i16 = 0;
const SIEGE_FIGURE: i16 = 1;
const TUTORIAL_FIGURE: i16 = 1;
/// The answer to a warning that goes ahead regardless.
const GO_AHEAD: i16 = 1;

/// A colony's last people may leave it without the second warning while their power has
/// another colony, or until this year.
const LAST_YEAR_OF_FREE_ABANDONING: i16 = 1575;
const COLONIES_TO_ABANDON_ONE_FREELY: u8 = 2;
const ABANDON_TEXT: &[u8] = b"ABANDON";
const LAST_COLONY_ABANDON_TEXT: &[u8] = b"ABANDON2";

/// The popup of a tribe's claim, and its answers.
const CLAIM_POPUP_BYTES: u16 = 0x800;
const CLAIM_TEXT: &[u8] = b"INDIANLAND";
const PAID_TEXT: &[u8] = b"INDIANBRIBE";
const PLAIN_POPUP: i16 = 0;
const RESPECT_THE_CLAIM: i16 = 1;
const PAY_FOR_THE_LAND: i16 = 2;
const PAYMENT_ITEM: i16 = 1;
const GREYED: i16 = 1;
const NO_CLAIM: i8 = -1;
const FIRST_TRIBE_NATION: i16 = 4;
const MIDDLE_OF_COLONY_MAP: i16 = 2;
const COLONY_MAP_SIDE: usize = 5;
const ANY_NATION: i16 = -1;
const ANY_LAND: i16 = -1;
const NAME_SLOT: i16 = 0;
const PRICE_NUMBER: i16 = 1;

/// Jobs from this one on are not worked on the colony's land.
const FIRST_JOB_OFF_THE_LAND: i16 = 9;
const SOUND_OF_AMEN: u16 = 0x8024;

const TUTORIAL_FLAG: i16 = 0x0080;
const STOCKADE_TUTORIAL_SHOWN: i16 = 0x0400;
const STOCKADE_TUTORIAL_TEXT: &[u8] = b"TUTORIAL7";
const PEOPLE_FOR_THE_STOCKADE_TUTORIAL: i8 = 3;
const STOCKADE: i16 = 0;
const NOBODY_BROUGHT_IN: i16 = -1;

/// The original's `try_to_set_job`: moves one of the current colony's people to `job` on
/// the colony screen, unless the advisor's objection stands or the player respects a
/// tribe's claim on the land noted for the move. Gives nought when the person was moved.
#[allow(clippy::too_many_arguments)]
pub fn try_to_set_job(
    game: &mut Game,
    host: &mut (impl Drawing
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    clock: &mut dyn TickClock,
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    colony_screen: &mut Screen,
    colonist: i16,
    job: i16,
    fonts: PopupFonts,
) -> i16 {
    let mut claim_popup = Popup::default();
    popup_ctor(
        host,
        &mut claim_popup,
        CLAIM_POPUP_BYTES,
        fonts.normal,
        &game.control_look,
    );
    win_disable_1010_e459(host, colony_screen);
    let old_job = get_job(game, colonist);
    let specialty = get_specialty(game, colonist);
    let is_moved = is_allowed_by_the_advisor(game, host, controls, report, colonist, job, fonts)
        && is_allowed_by_the_tribe(game, host, controls, report, &mut claim_popup, fonts);
    if is_moved {
        move_colonist(
            game, host, clock, controls, report, colonist, job, old_job, specialty, fonts,
        );
    }
    game.pending_land_use.is_noted = 0;
    win_enable_1010_e4d4(host, colony_screen);
    popup_dtor(game, host, controls, report, &mut claim_popup, fonts.normal);
    if is_moved {
        MOVED
    } else {
        NOT_MOVED
    }
}

/// Shows the advisor's objection to the move, if there is one, and whether the move goes
/// ahead: with no objection, or past a warning the player answers to go ahead.
fn is_allowed_by_the_advisor(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    colonist: i16,
    job: i16,
    fonts: PopupFonts,
) -> bool {
    let objection = job_change_legal(game, host, controls, report, colonist, job, fonts);
    let (text, figure) = match objection {
        NO_OBJECTION => return true,
        COLONY_ABANDONED => {
            let text = abandoning_text(game);
            return popm(game, host, controls, report, text, ADVISOR_FIGURE, fonts) == GO_AHEAD;
        }
        STOCKADE_KEPT => (&b"KEEPSTOCKADE"[..], ADVISOR_FIGURE),
        MORE_THAN_THREE => (&b"MORETHANTHREE"[..], ADVISOR_FIGURE),
        COLONY_FULL => {
            name_the_colony(game);
            (&b"FULL"[..], ADVISOR_FIGURE)
        }
        UNIVERSITY_FULL => (&b"UNIV3"[..], ADVISOR_FIGURE),
        COLLEGE_FULL => (&b"COLLEGE2"[..], ADVISOR_FIGURE),
        SCHOOLHOUSE_FULL => (&b"SCHOOL1"[..], ADVISOR_FIGURE),
        NOTHING_TO_TEACH => (&b"NOTEACHER"[..], ADVISOR_FIGURE),
        COLLEGE_NEEDED => {
            name_the_specialty(game, colonist);
            (&b"NEEDCOLLEGE"[..], ADVISOR_FIGURE)
        }
        UNIVERSITY_NEEDED => {
            name_the_specialty(game, colonist);
            (&b"NEEDUNIVERSITY"[..], ADVISOR_FIGURE)
        }
        NO_DOCKS => (&b"NODOCKS"[..], HARBOUR_FIGURE),
        UNDER_SIEGE => (&b"SIEGE"[..], SIEGE_FIGURE),
        _ => return false,
    };
    popm(game, host, controls, report, text, figure, fonts);
    false
}

/// The warning against leaving a colony empty: a stronger one for a power's last colony
/// once the early years are over.
fn abandoning_text(game: &mut Game) -> &'static [u8] {
    name_the_colony(game);
    let nation = usize::from(game.colonies[game.current.colony_record].nation());
    let is_last_colony = game.standings.colony_counts[nation] < COLONIES_TO_ABANDON_ONE_FREELY;
    if is_last_colony && game.header.year() > LAST_YEAR_OF_FREE_ABANDONING {
        LAST_COLONY_ABANDON_TEXT
    } else {
        ABANDON_TEXT
    }
}

fn name_the_colony(game: &mut Game) {
    let colony = game.colonies[game.current.colony_record];
    let name = terminated_text(&colony.0, colony::NAME_OFFSET, ROUTINE);
    set_name_slot_1010_e658(&mut game.message_arguments, NAME_SLOT, name);
}

fn name_the_specialty(game: &mut Game, colonist: i16) {
    let specialty = get_specialty(game, colonist);
    let position = field_position::<Specialty>(specialty, SPECIALTY_NAME_OFFSET);
    let name = table_i16(&game.specialties, position, ROUTINE);
    popup_say(game, NAME_SLOT, name);
}

/// Whether the land noted for the move may be worked: it is when no tribe at peace with the
/// colony's power claims it, when the player pays the tribe's price, or when the player
/// takes it regardless. A price paid ends the claim.
fn is_allowed_by_the_tribe(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    claim_popup: &mut Popup,
    fonts: PopupFonts,
) -> bool {
    let land = game.pending_land_use;
    if land.is_noted == 0 {
        return true;
    }
    let (column, row) = colony_map_place(land.column, land.row);
    let claim = i16::from(game.land_claims[column][row]);
    let colony = game.colonies[game.current.colony_record];
    let nation = i16::from(colony.nation());
    let is_claimed_by_a_tribe_at_peace =
        claim >= 0 && get_treaty(&game.nations, &game.tribes, claim, nation) & PEACE_TERM != 0;
    if !is_claimed_by_a_tribe_at_peace {
        return true;
    }
    let x = i16::from(colony.x())
        .wrapping_add(land.column)
        .wrapping_sub(MIDDLE_OF_COLONY_MAP);
    let y = i16::from(colony.y())
        .wrapping_add(land.row)
        .wrapping_sub(MIDDLE_OF_COLONY_MAP);
    let price = ask_the_price(game, claim, nation, x, y);
    show_plain_dialog_1010_ec06(
        game,
        host,
        controls,
        report,
        claim_popup,
        CLAIM_TEXT,
        PLAIN_POPUP,
        fonts,
    );
    if check_gold(&game.nations, nation) < i32::from(price) {
        popup_grey(claim_popup, PAYMENT_ITEM, GREYED);
    }
    match popup_run_thunk_1010_e4b1(game, host, controls, claim_popup, report) {
        RESPECT_THE_CLAIM => false,
        PAY_FOR_THE_LAND => {
            pay_for_the_land(
                game, host, controls, report, nation, price, column, row, fonts,
            );
            true
        }
        _ => true,
    }
}

/// The place of the colony screen's map, which stops with a message where the original
/// would read past its table of claims.
fn colony_map_place(column: i16, row: i16) -> (usize, usize) {
    let within = |place: i16| {
        usize::try_from(place)
            .ok()
            .filter(|&place| place < COLONY_MAP_SIDE)
    };
    match (within(column), within(row)) {
        (Some(column), Some(row)) => (column, row),
        _ => panic!(
            "{ROUTINE} reads the claim on place ({column}, {row}) of a colony map {COLONY_MAP_SIDE} \
             places square"
        ),
    }
}

/// Names the claiming tribe and its price for the land at (`x`, `y`), the price of the
/// tribe's settlement nearest it, and makes the tribe current. Gives the price.
fn ask_the_price(game: &mut Game, claim: i16, nation: i16, x: i16, y: i16) -> i16 {
    let adjective = get_adjective(game, claim);
    popup_say(game, NAME_SLOT, adjective);
    find_close_village(game, x, y, ANY_NATION, ANY_LAND);
    set_tribe(game, claim.wrapping_sub(FIRST_TRIBE_NATION));
    let settlement = game.current.settlement_requested;
    let price = village_bribe(game, settlement, nation, x, y);
    set_text_arg_i_1010_ebb0(&mut game.message_arguments, PRICE_NUMBER, price);
    game.popup_tribe = game.current.tribe_requested;
    price
}

#[allow(clippy::too_many_arguments)]
fn pay_for_the_land(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    nation: i16,
    price: i16,
    column: usize,
    row: usize,
    fonts: PopupFonts,
) {
    subtract_gold(&mut game.nations, nation, i32::from(price));
    let sales = &mut game.tribes[game.current.tribe_record].0[LAND_SALES_OFFSET];
    *sales = sales.wrapping_add(1);
    game.land_claims[column][row] = NO_CLAIM;
    set_indian(game, column as i16, row as i16, true);
    let tribe = game.current.tribe_requested;
    popi(game, host, controls, report, PAID_TEXT, tribe, fonts);
}

/// Moves the person, then gives the amen of a preacher or missionary put to the work they
/// are expert at, the tutorial's word on stockades, and the colony screen's picks.
#[allow(clippy::too_many_arguments)]
fn move_colonist(
    game: &mut Game,
    host: &mut (impl Drawing
              + WindowSystem
              + SystemControls
              + TickClock
              + Resources
              + CdPlayer
              + SoundPlayer),
    clock: &mut dyn TickClock,
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    colonist: i16,
    job: i16,
    old_job: i16,
    specialty: i16,
    fonts: PopupFonts,
) {
    let population = i16::from(game.colonies[game.current.colony_record].population());
    if job >= FIRST_JOB_OFF_THE_LAND && population > colonist {
        pick_up_colonist(game, host, controls, report, colonist, fonts);
    }
    // BUG(1995) B114: where set_job cannot make the move its answer is unset, and that
    // answer is noted as the person picked and brought in.
    let person = set_job(game, host, clock, controls, report, colonist, job, fonts);
    let is_preaching_job = job == MISSIONARY || job == PREACHER;
    if is_preaching_job && job == specialty {
        sound_play(game, host, SOUND_OF_AMEN);
    }
    show_the_stockade_tutorial(game, host, controls, report, fonts);
    if old_job >= COLONIST {
        game.person_brought_in = person;
    } else if job >= COLONIST {
        game.person_brought_in = NOBODY_BROUGHT_IN;
    }
    game.row_colonist = person;
    game.selected_colonist = person;
    if game.colonies[game.current.colony_record].population() == 0 {
        game.is_colony_window_running = false;
    }
}

/// In the tutorial, once: a colony of three without a stockade is told about them.
fn show_the_stockade_tutorial(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    fonts: PopupFonts,
) {
    let header = &game.header;
    let is_due = header.game_flags() & TUTORIAL_FLAG != 0
        && header.hint_flags() & STOCKADE_TUTORIAL_SHOWN == 0
        && game.colonies[game.current.colony_record].population()
            >= PEOPLE_FOR_THE_STOCKADE_TUTORIAL
        && has_building(game, STOCKADE) == 0;
    if !is_due {
        return;
    }
    name_the_colony(game);
    popm(
        game,
        host,
        controls,
        report,
        STOCKADE_TUTORIAL_TEXT,
        TUTORIAL_FIGURE,
        fonts,
    );
    let hint_flags = game.header.hint_flags() | STOCKADE_TUTORIAL_SHOWN;
    game.header.set_hint_flags(hint_flags);
}
