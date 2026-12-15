//! Letting go of the opening's window.

use crate::color_tables::ctable_dtor;
use crate::drawing::Sprite;
use crate::event_table::{
    set_on_keydown_after_1010_2cdd, set_on_lclick_1010_2c6b, set_on_rclick_1010_2ca4, EventTable,
    Handler,
};
use crate::game::Game;
use crate::host::{Drawing, Resources, WindowSystem};
use crate::opening::{Opening, OpeningResources};
use crate::system_resources::{
    msrelease_resource_1010_2d8e, msunlock_resource_1010_2d72, ResourceRef,
};
use crate::window_making_copies::game_win_dtor_1010_2daa;

const ROUTINE: &str = "Opening_dtor";

/// The original's `Opening_dtor`: stops watching for low memory, lets go of the game's
/// resources the opening held, takes the opening's handlers off the backdrop, and then
/// disposes of the window's pictures, its colours, its ports and the window itself.
pub fn opening_dtor(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem + Resources),
    opening: &mut Opening,
) {
    // The original also clears its pointer to the opening here; the port has none, as the
    // opening is handed to its handlers.
    host.disable_low_memory_check();
    let held = held_in_the_order_let_go(&opening.resources);
    for resource in held {
        msunlock_resource_1010_2d72(host, resource);
    }
    for resource in held {
        msrelease_resource_1010_2d8e(host, resource);
    }
    take_the_handlers_off(backdrop_table(game));
    dispose_of_the_pictures(host, opening);
    ctable_dtor(host, &opening.colors);
    host.dispose_port(&mut opening.behind_ship);
    host.dispose_port(&mut opening.scene);
    game_win_dtor_1010_2daa(host, &mut opening.window);
}

/// The resources in the order the original lets go of them, the credits' places after the
/// creatures' events.
fn held_in_the_order_let_go(resources: &OpeningResources) -> [ResourceRef; 4] {
    [
        resources.ship_path,
        resources.credit_times,
        resources.monster_events,
        resources.credit_spots,
    ]
}

fn backdrop_table(game: &mut Game) -> &mut EventTable {
    &mut game
        .backdrop
        .as_mut()
        .unwrap_or_else(|| panic!("{ROUTINE} takes its handlers off a backdrop that is not open"))
        .table
}

fn take_the_handlers_off(table: &mut EventTable) {
    set_on_lclick_1010_2c6b(table, Handler::NONE);
    set_on_rclick_1010_2ca4(table, Handler::NONE);
    set_on_keydown_after_1010_2cdd(table, Handler::NONE);
}

/// Disposes of every picture, the last of the window's tables of pictures first and each
/// table from its end, as the window's members are disposed of in the reverse of their order.
fn dispose_of_the_pictures(host: &mut impl Drawing, opening: &mut Opening) {
    let tables_last_first: [&mut [Sprite]; 12] = [
        &mut opening.credit_banners,
        &mut opening.monster6,
        &mut opening.monster5,
        &mut opening.timed_monster,
        &mut opening.sailing_frames,
        &mut opening.monster4,
        &mut opening.monster3,
        &mut opening.monster2,
        &mut opening.anchored_frames,
        &mut opening.monster1,
        &mut opening.stopping_frames,
        std::slice::from_mut(&mut opening.logo),
    ];
    for table in tables_last_first {
        for picture in table.iter_mut().rev() {
            host.dispose_sprite(picture);
        }
    }
}
