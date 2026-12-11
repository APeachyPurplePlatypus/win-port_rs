//! Bringing a building that has just been built onto the colony screen.

use crate::colony_facts::has_building;
use crate::current::set_colony;
use crate::drawing::{sprite_height_1010_e681, sprite_width_1010_e60f, Port, Sprite};
use crate::game::{Game, SITE_COUNT};
use crate::host::{Drawing, WindowSystem};
use crate::port_making::grport_ctor;
use crate::row_wipe::{wipe_rows, Wipe};
use crate::screen_area::{Point, Rect};
use crate::screen_windows::ColonyWindow;
use crate::window_classes::ChildWindowParts;

/// No building waits to be brought onto the colony screen.
pub const NO_NEW_BUILDING: i16 = -1;

const STOCKADE: i16 = 0;
const WAREHOUSE: i16 = 15;
const WAREHOUSE_EXPANSION: i16 = 16;
const STABLES: i16 = 17;
/// The buildings whose picture depends on whether the colony has a warehouse and stables.
const BUILDINGS_DRAWN_WITH_THE_WAREHOUSE: [i16; 2] = [WAREHOUSE, STABLES];

/// The pictures of the buildings follow this one, which stands for a stockade the colony
/// does not have.
const FIRST_BUILDING_PICTURE: i16 = 0x15e;
const NO_STOCKADE_PICTURE: i16 = 0;

const ROWS_AT_A_TIME: i16 = 3;
const TICKS_BETWEEN_PASSES: i16 = 1;

/// The original's `ColonyWin_DoBuildingFizzle`: makes the window's colony the current one
/// and has the icons' counts drawn as the player chose. Where a building waits to be
/// brought in, its picture is brought onto its place in the window a few rows at a time,
/// and no building waits any more.
pub fn colony_win_do_building_fizzle(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem),
    window: &ChildWindowParts,
    colony_window: &ColonyWindow,
) {
    let mut picture_port = Port::default();
    grport_ctor(&mut picture_port);
    let mut picture = Sprite::EMPTY;
    set_colony(game, colony_window.colony);
    game.draw_labels = i16::from(game.show_icon_counts);
    if game.new_building != NO_NEW_BUILDING {
        bring_in_the_new_building(game, host, window, &mut picture_port, &mut picture);
        game.new_building = NO_NEW_BUILDING;
    }
    host.dispose_sprite(&mut picture);
    host.dispose_port(&mut picture_port);
}

fn bring_in_the_new_building(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem),
    window: &ChildWindowParts,
    picture_port: &mut Port,
    picture: &mut Sprite,
) {
    let (building, place) = site_of_the_new_building(game);
    let picture_number = building_picture(game, building);
    host.init_sprite(picture, picture_number.wrapping_add(FIRST_BUILDING_PICTURE));
    let whole_picture = Rect {
        left: 0,
        top: 0,
        right: sprite_width_1010_e60f(picture),
        bottom: sprite_height_1010_e681(picture),
    };
    host.init_port(picture_port, Some(&whole_picture));
    let background = i16::from(game.draw_color);
    host.fill_area(picture_port, &whole_picture, background);
    host.draw_sprite(picture, picture_port, 0, 0);
    let frame = &window.frame.rect;
    let wipe = Wipe {
        area: whole_picture,
        x: frame.left.wrapping_add(place.x),
        y: frame.top.wrapping_add(place.y),
        transparent_color: background,
        rows_at_a_time: ROWS_AT_A_TIME,
    };
    wipe_rows(
        &mut game.random,
        host,
        picture_port,
        &window.window,
        &wipe,
        TICKS_BETWEEN_PASSES,
    );
}

/// The building of the place the new building stands at, and where that place is. Where no
/// place holds the new building, the last place is taken.
fn site_of_the_new_building(game: &Game) -> (i16, Point) {
    let site = (0..SITE_COUNT)
        .find(|&site| i16::from(game.site_buildings[site]) == game.new_building)
        .unwrap_or(SITE_COUNT - 1);
    (i16::from(game.site_buildings[site]), game.site_places[site])
}

/// The picture of a building, counted from [`FIRST_BUILDING_PICTURE`]: the building's own,
/// but none where the new building is a stockade the colony does not have, the stables'
/// for the warehouse and the stables where the colony has no warehouse, and the warehouse
/// expansion's for them where it has a warehouse and stables.
fn building_picture(game: &Game, building: i16) -> i16 {
    let mut picture = picture_of(building);
    if game.new_building == STOCKADE && has_building(game, STOCKADE) == 0 {
        picture = NO_STOCKADE_PICTURE;
    }
    if BUILDINGS_DRAWN_WITH_THE_WAREHOUSE.contains(&building) {
        if has_building(game, WAREHOUSE) == 0 {
            picture = picture_of(STABLES);
        } else if has_building(game, STABLES) != 0 {
            picture = picture_of(WAREHOUSE_EXPANSION);
        }
    }
    picture
}

fn picture_of(building: i16) -> i16 {
    building.wrapping_add(1)
}
