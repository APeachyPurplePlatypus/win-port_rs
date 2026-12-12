//! Making the pictures of the edge of what a nation has seen, one for each set of sides
//! left unseen.

use crate::drawing::{Port, Sprite};
use crate::game::Game;
use crate::host::Drawing;
use crate::map_pictures::EDGE_SPRITE_COUNT;
use crate::port_making::grport_ctor;

const PICTURE_SIZE: i16 = 0x20;
/// The terrain picture each edge piece is drawn over.
const UNSEEN_GROUND: usize = 149;
/// The edge seen on one side only, by the side's bit, and the terrain picture it is made
/// from, in the order the pieces are made and drawn.
const ONE_SIDED_EDGES: [(usize, usize); 4] = [(8, 105), (4, 107), (2, 108), (1, 106)];
const PIECE_TRANSPARENT_COLOR: u8 = 0x31;
const EDGE_TRANSPARENT_COLOR: u8 = 0;
const CLEARED_COLOR: i16 = 0;

/// The original's `init_cloak_sprites`: makes each one-sided edge picture by drawing its
/// piece over the unseen ground, then every edge picture by drawing together the one-sided
/// pictures its sides name, all in a port of a picture's size.
pub fn init_cloak_sprites(game: &mut Game, host: &mut impl Drawing) {
    let mut port = Port::default();
    grport_ctor(&mut port);
    host.init_port_sized(&mut port, PICTURE_SIZE, PICTURE_SIZE);
    let art = &mut game.map_art;
    host.draw_sprite(&art.terrain[UNSEEN_GROUND], &port, 0, 0);
    for (side, piece) in ONE_SIDED_EDGES {
        host.draw_sprite(&art.terrain[UNSEEN_GROUND], &port, 0, 0);
        host.draw_sprite(&art.terrain[piece], &port, 0, 0);
        cut_whole_port(host, &port, &mut art.edges[side], PIECE_TRANSPARENT_COLOR);
    }
    for unseen_sides in 0..EDGE_SPRITE_COUNT {
        host.fill_port(&port, CLEARED_COLOR);
        for (side, _) in ONE_SIDED_EDGES {
            if unseen_sides & side != 0 {
                host.draw_sprite(&art.edges[side], &port, 0, 0);
            }
        }
        cut_whole_port(
            host,
            &port,
            &mut art.edges[unseen_sides],
            EDGE_TRANSPARENT_COLOR,
        );
    }
    host.dispose_port(&mut port);
}

fn cut_whole_port(host: &mut impl Drawing, port: &Port, picture: &mut Sprite, transparent: u8) {
    host.extract_sprite(picture, port, transparent, 0, 0, PICTURE_SIZE, PICTURE_SIZE);
}
