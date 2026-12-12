//! Cutting the pictures of water out of their sheet when the game starts.

use crate::desktop_backdrop::GAME_PALETTE_AT;
use crate::game::Game;
use crate::host::{Drawing, WindowSystem};
use crate::port_setup::grport_init_wh_1008_d6e7;
use crate::sprite_sheet::{sprite_extract_from_sheet, SheetPlace};

const WATER_SHEET: i16 = 0xcc;
const WATER_SHEET_FIRST_COLOR: i16 = 0x28;
const WATER_SHEET_COLOR_COUNT: i16 = 0x66;
const TRANSPARENT_COLOR: i16 = 0x31;
const PICTURE_SIZE: i16 = 0x20;
/// How far apart the pictures are on the sheet: a picture and a line between pictures.
const PICTURE_STEP: i16 = PICTURE_SIZE + 1;

/// Where the block of four pictures, two across and two down, is on the sheet, and where
/// its pictures go among the terrain pictures, row by row.
const BLOCK_LEFT: i16 = 0xcf;
const BLOCK_TOP: i16 = 0xb7;
const BLOCK_PICTURES_AT: usize = 151;
/// Where the two rows of sixteen pictures are on the sheet, and where the first row's
/// first picture goes among the terrain pictures; the second row's follow the first's.
const ROWS_LEFT: i16 = 0xd;
const ROWS_TOP: i16 = 0x52;
const ROW_PICTURES_AT: usize = 1;
const PICTURES_IN_A_ROW: usize = 16;

/// The original's `init_water_sprites`: loads the sheet of water pictures into the sprite
/// sheet's port in the game's colours, cuts out a block of four and two rows of sixteen
/// into the terrain pictures, and leaves the sheet's port without a surface.
pub fn init_water_sprites(game: &mut Game, host: &mut (impl Drawing + WindowSystem)) {
    host.load_picture(
        &mut game.sprite_sheet,
        WATER_SHEET,
        WATER_SHEET_FIRST_COLOR,
        WATER_SHEET_COLOR_COUNT,
        GAME_PALETTE_AT,
    );
    host.lock_port(&mut game.sprite_sheet);
    let block = [(0, 0), (1, 0), (0, 1), (1, 1)];
    for (offset, (across, down)) in block.into_iter().enumerate() {
        let x = BLOCK_LEFT + across * PICTURE_STEP;
        let y = BLOCK_TOP + down * PICTURE_STEP;
        cut_terrain_picture(game, host, BLOCK_PICTURES_AT + offset, x, y);
    }
    for row in 0..2 {
        let y = ROWS_TOP + row as i16 * PICTURE_STEP;
        for column in 0..PICTURES_IN_A_ROW {
            let x = ROWS_LEFT + column as i16 * PICTURE_STEP;
            let picture = ROW_PICTURES_AT + row * PICTURES_IN_A_ROW + column;
            cut_terrain_picture(game, host, picture, x, y);
        }
    }
    host.unlock_port(&mut game.sprite_sheet);
    grport_init_wh_1008_d6e7(host, &mut game.sprite_sheet);
}

fn cut_terrain_picture(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem),
    picture: usize,
    x: i16,
    y: i16,
) {
    let place = SheetPlace {
        x,
        y,
        width: PICTURE_SIZE,
        height: PICTURE_SIZE,
    };
    let mut cut = game.map_art.terrain[picture];
    sprite_extract_from_sheet(game, host, &mut cut, TRANSPARENT_COLOR, place);
    game.map_art.terrain[picture] = cut;
}
