//! The building sites of the colony screen: on each, the building or the bare ground, what
//! is made in it, who works in it, and how many levels of a warehouse or capitol it has.

use crate::cash_flow::output_of_building;
use crate::colony::Colony;
use crate::colony_facts::{base_building, has_building, job_of_building};
use crate::colony_ground::colony_win_draw_atree;
use crate::colony_people::guys_at_building;
use crate::colony_rows::{colony_win_draw_fort, colony_win_draw_individual, SLOT_KINDS};
use crate::control_chain::Controls;
use crate::current::set_colony;
use crate::drawing::{Port, Sprite};
use crate::drawn_icons::draw_icon_row;
use crate::game::{Game, SITE_COUNT};
use crate::host::{Drawing, Resources, SystemControls, TickClock, WindowSystem};
use crate::icon_row::IconRowPlace;
use crate::popup_text::PopupFonts;
use crate::screen_area::{Point, Rect};
use crate::screen_windows::{colony_win_update_colony, ColonyWindow, ScreenPicture};
use crate::text::{write_decimal, LONGEST_NUMBER_BYTES};
use crate::window_classes::ReportWindowParts;
use crate::window_ref::Screen;
use crate::window_system::copy_rect_to_screen_1010_e6a4;

const ROUTINE: &str = "ColonyWin_DrawABuilding";

const STOCKADE: i16 = 0;
const WAREHOUSE: i16 = 15;
const WAREHOUSE_EXPANSION: i16 = 16;
const STABLES: i16 = 17;
const PRINTING_PRESS: i16 = 19;
const NEWSPAPER: i16 = 20;
const CAPITOL: i16 = 30;

/// The pictures of the buildings follow this one, which stands for a stockade the colony
/// does not have.
const FIRST_BUILDING_PICTURE: i16 = 0x15e;
const NO_STOCKADE_PICTURE: i16 = 0;

/// What is made is drawn in a row this far in from each end of the kind's place for it,
/// and the stables' further down, below the warehouse it shares a site with.
const OUTPUT_INSET: i16 = 5;
const STABLES_OUTPUT_DOWN: i16 = 0x14;
const OUTPUT_STYLE: i16 = 0;

/// The number of levels is written in the middle of the site, twice a pixel apart, and the
/// stables' site's higher up.
const LEVELS_COLOR: u8 = 0xff;
const STABLES_LEVELS_UP: i16 = 11;
const LEVELS_ALIGNMENT: i16 = 0;

/// The part of the colony screen the building sites fill, from its corner.
const SITES_WIDTH: i16 = 0x190;
const SITES_HEIGHT: i16 = 0x109;

/// Where things are drawn on a building site of each kind, from the site's corner, as the
/// program's data holds it: how big the site is, where its row of workers starts, and where
/// its row of what is made starts and how wide it is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SiteKindLayout {
    pub width: i16,
    pub height: i16,
    pub workers_across: i16,
    pub workers_down: i16,
    pub output_across: i16,
    pub output_down: i16,
    pub output_width: i16,
}

impl SiteKindLayout {
    pub const NOTHING: SiteKindLayout = SiteKindLayout {
        width: 0,
        height: 0,
        workers_across: 0,
        workers_down: 0,
        output_across: 0,
        output_down: 0,
        output_width: 0,
    };
}

/// Where on the window a site is, and how it is laid out.
struct SitePlace<'place> {
    port: &'place Port,
    frame: &'place Rect,
    window: &'place ColonyWindow,
    x: i16,
    y: i16,
    kind: i16,
}

/// The original's `ColonyWin_DrawABuilding`: draws a building of the window's colony on its
/// site at a place in the colony window, unless it is the building being brought in. On it
/// go what is made there, the people who work in it, or the colonists on the colony's
/// square for a stockade with units before it, and the number of levels of a warehouse or
/// capitol that has more than one. The icons' counts are drawn as the player chose, and not
/// after, unless the building is the one being brought in.
#[allow(clippy::too_many_arguments)]
pub fn colony_win_draw_abuilding(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    window_port: &Port,
    frame: &Rect,
    window: &ColonyWindow,
    building: i16,
    x: i16,
    y: i16,
    kind: i16,
    fonts: PopupFonts,
) {
    let mut picture = Sprite::EMPTY;
    set_colony(game, window.colony);
    game.draw_labels = i16::from(game.show_icon_counts);
    let picture_number = site_picture(game, building);
    host.init_sprite(
        &mut picture,
        picture_number.wrapping_add(FIRST_BUILDING_PICTURE),
    );
    if game.new_building != building {
        let site = SitePlace {
            port: window_port,
            frame,
            window,
            x,
            y,
            kind,
        };
        draw_site(
            game, host, controls, report, &site, building, &picture, fonts,
        );
        game.draw_labels = 0;
    }
    host.dispose_sprite(&mut picture);
}

/// The picture of a building, counted from [`FIRST_BUILDING_PICTURE`]: the building's own,
/// but none for a stockade the colony does not have, the stables' for the warehouse and the
/// stables where the colony has no warehouse, and the warehouse expansion's for them where
/// it has a warehouse and stables.
fn site_picture(game: &Game, building: i16) -> i16 {
    if building == STOCKADE && has_building(game, STOCKADE) == 0 {
        return NO_STOCKADE_PICTURE;
    }
    if building != WAREHOUSE && building != STABLES {
        return picture_of(building);
    }
    if has_building(game, WAREHOUSE) == 0 {
        picture_of(STABLES)
    } else if has_building(game, STABLES) != 0 {
        picture_of(WAREHOUSE_EXPANSION)
    } else {
        picture_of(building)
    }
}

fn picture_of(building: i16) -> i16 {
    building.wrapping_add(1)
}

/// Panics for a kind of site the program's data does not lay out: the original would read
/// past its tables.
fn site_kind_layout(game: &Game, kind: i16) -> SiteKindLayout {
    usize::try_from(kind)
        .ok()
        .and_then(|kind| game.site_kind_layouts.get(kind))
        .copied()
        .unwrap_or_else(|| panic!("{ROUTINE} reads the layout of site kind {kind} of {SLOT_KINDS}"))
}

#[allow(clippy::too_many_arguments)]
fn draw_site(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    site: &SitePlace,
    building: i16,
    picture: &Sprite,
    fonts: PopupFonts,
) {
    let left = site.frame.left.wrapping_add(site.x);
    let top = site.frame.top.wrapping_add(site.y);
    host.draw_sprite(picture, site.port, left, top);
    let job = job_of_building(&game.job_of_building, building);
    // The warehouse's site shows the stables' work once the colony has stables.
    let worked_building = if building == WAREHOUSE && has_building(game, STABLES) != 0 {
        STABLES
    } else {
        building
    };
    let is_worked = job >= 0 || [PRINTING_PRESS, NEWSPAPER, STABLES].contains(&worked_building);
    if is_worked {
        draw_output(game, host, site, worked_building);
        draw_workers(
            game,
            host,
            controls,
            report,
            site,
            worked_building,
            job,
            fonts,
        );
    }
    draw_levels(game, host, site, worked_building);
}

fn draw_output(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    site: &SitePlace,
    building: i16,
) {
    let output = output_of_building(game, building);
    if output.amount == 0 {
        return;
    }
    let output_down = if building == STABLES {
        STABLES_OUTPUT_DOWN
    } else {
        0
    };
    let layout = site_kind_layout(game, site.kind);
    let start = (
        layout
            .output_across
            .wrapping_add(site.x)
            .wrapping_add(site.frame.left)
            .wrapping_add(OUTPUT_INSET),
        layout
            .output_down
            .wrapping_add(site.y)
            .wrapping_add(output_down)
            .wrapping_add(site.frame.top),
    );
    let span = layout.output_width.wrapping_sub(2 * OUTPUT_INSET);
    let place = IconRowPlace {
        span,
        wider_span: span,
        style: OUTPUT_STYLE,
    };
    draw_icon_row(
        game,
        host,
        site.port,
        output.picture,
        output.amount,
        output.amount,
        start,
        place,
        output.extra,
    );
}

/// The people working in the building; for a stockade, fort or fortress with units before
/// it, the colonists on the colony's square, as many as there are units.
#[allow(clippy::too_many_arguments)]
fn draw_workers(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    site: &SitePlace,
    building: i16,
    job: i16,
    fonts: PopupFonts,
) {
    let workers = guys_at_building(game, building);
    let workers_place = |game: &Game| {
        let layout = site_kind_layout(game, site.kind);
        (
            layout.workers_across.wrapping_add(site.x),
            layout.workers_down.wrapping_add(site.y),
        )
    };
    if workers > 0 {
        let (across, down) = workers_place(game);
        colony_win_draw_individual(
            game,
            host,
            site.port,
            site.frame,
            site.window,
            job,
            across,
            down,
            site.kind,
        );
    } else if workers < 0 && base_building(game, building) == STOCKADE {
        let (across, down) = workers_place(game);
        colony_win_draw_fort(
            game,
            host,
            controls,
            report,
            site.port,
            site.frame,
            site.window,
            across,
            down,
            workers.wrapping_neg(),
            fonts,
        );
    }
}

/// The number of levels of a warehouse or capitol, where it has more than one.
fn draw_levels(game: &Game, drawing: &mut impl Drawing, site: &SitePlace, building: i16) {
    let (shown_building, levels_down) = if building == STABLES {
        let shown = if has_building(game, WAREHOUSE) != 0 {
            WAREHOUSE
        } else {
            building
        };
        (shown, STABLES_LEVELS_UP.wrapping_neg())
    } else {
        (building, 0)
    };
    let colony = colony_record(game, site.window);
    let levels = match shown_building {
        WAREHOUSE => colony.warehouse_level(),
        CAPITOL => colony.capitol_level(),
        _ => 0,
    };
    if levels <= 1 {
        return;
    }
    let mut number_bytes = [0; LONGEST_NUMBER_BYTES];
    let text = write_decimal(i32::from(levels), &mut number_bytes);
    let layout = site_kind_layout(game, site.kind);
    let left = (layout.width >> 1).wrapping_add(site.frame.left.wrapping_add(site.x));
    let top = (layout.height >> 1)
        .wrapping_add(site.frame.top.wrapping_add(site.y))
        .wrapping_add(levels_down);
    drawing.set_text_color(LEVELS_COLOR);
    for across in [left, left.wrapping_add(1)] {
        drawing.draw_text(
            site.port,
            &game.fonts.heading,
            text,
            across,
            top,
            LEVELS_ALIGNMENT,
        );
    }
}

fn colony_record<'game>(game: &'game Game, window: &ColonyWindow) -> &'game Colony {
    usize::try_from(window.colony)
        .ok()
        .and_then(|colony| game.colonies.get(colony))
        .unwrap_or_else(|| panic!("{ROUTINE} reads colony {}", window.colony))
}

/// The original's `ColonyWin_DrawBuildings`: draws the colony screen's fifteen building
/// sites over its picture, each place's building or, where it has none, its ground; with
/// `is_shown_at_once`, the sites are copied to the screen.
#[allow(clippy::too_many_arguments)]
pub fn colony_win_draw_buildings(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + SystemControls + TickClock + Resources),
    controls: &mut Controls,
    report: &mut ReportWindowParts,
    colony_screen: &ScreenPicture,
    screen: &Screen,
    window: &ColonyWindow,
    is_shown_at_once: bool,
    fonts: PopupFonts,
) {
    set_colony(game, window.colony);
    colony_win_update_colony(host, colony_screen, 0, 0, SITES_WIDTH, SITES_HEIGHT);
    let port = colony_screen.window_port;
    let frame = colony_screen.shown_at;
    for site in 0..SITE_COUNT {
        let building = i16::from(game.site_buildings[site]);
        let Point { x, y } = game.site_places[site];
        let kind = i16::from(game.site_kinds[site]);
        if building >= 0 {
            colony_win_draw_abuilding(
                game, host, controls, report, port, frame, window, building, x, y, kind, fonts,
            );
        } else {
            colony_win_draw_atree(game, host, port, frame, window, x, y, kind);
        }
    }
    if is_shown_at_once {
        let sites = Rect {
            left: frame.left,
            top: frame.top,
            right: frame.left.wrapping_add(SITES_WIDTH),
            bottom: frame.top.wrapping_add(SITES_HEIGHT),
        };
        copy_rect_to_screen_1010_e6a4(host, port, screen, Some(&sites));
    }
}
