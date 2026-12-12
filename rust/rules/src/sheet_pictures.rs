//! Cutting every picture the game draws out of its sheets of pictures when the game starts.

use crate::desktop_backdrop::GAME_PALETTE_AT;
use crate::drawing::{port_height_1008_d720, port_width_1008_d707, Port, Sprite};
use crate::edge_pictures::init_cloak_sprites;
use crate::game::{Game, FLAG_ART_COUNT, ICON_SPRITE_COUNT};
use crate::host::{Drawing, WindowSystem};
use crate::map_pictures::{BASE_SPRITE_COUNT, OVERLAY_SPRITE_COUNT, TERRAIN_SPRITE_COUNT};
use crate::port_making::grport_ctor;
use crate::port_setup::grport_init_wh_1008_d6e7;
use crate::sprite_sheet::{sprite_extract_from_sheet, SheetPlace};
use crate::water_pictures::init_water_sprites;

/// A sheet of pictures among the game's resources, and the colours of the game's palette
/// its own colours go into.
struct Sheet {
    picture: i16,
    first_colour: i16,
    colour_count: i16,
}

const MAIN_SHEET: Sheet = Sheet {
    picture: 0xc9,
    first_colour: 0x28,
    colour_count: 0x60,
};
const BACKGROUND_SHEET: Sheet = Sheet {
    picture: 0xcb,
    first_colour: 0x10,
    colour_count: 0x18,
};
const ROUTE_PANEL_SHEET: Sheet = Sheet {
    picture: 0xfc,
    first_colour: 0xef,
    colour_count: 7,
};

/// The colour left out of the pictures, so that what they are drawn over shows through.
const SEE_THROUGH: i16 = 0x31;
/// The colour left out of the third row of terrain pictures instead.
const SEE_THROUGH_OF_THE_THIRD_ROW: i16 = 0x51;
/// The colour left out of the parts other pictures are made from.
const SEE_THROUGH_OF_PARTS: i16 = 0x87;

const PICTURE_SIZE: i16 = 0x20;
const SMALL_PICTURE_SIZE: i16 = 0x10;
/// Pictures on a sheet are kept apart by a line one dot wide.
const LINE_BETWEEN_PICTURES: i16 = 1;
const HOT_SPOT_DOWN: i16 = 0;

/// The original keeps its pictures in one table, numbered from the grounds on: the
/// terrain pictures, the overlays, the icons, the flags' pictures, the background tile and
/// the route panel follow one another.
const FIRST_TERRAIN_PICTURE: usize = BASE_SPRITE_COUNT;
const FIRST_OVERLAY_PICTURE: usize = FIRST_TERRAIN_PICTURE + TERRAIN_SPRITE_COUNT;
const FIRST_ICON_PICTURE: usize = FIRST_OVERLAY_PICTURE + OVERLAY_SPRITE_COUNT;
const FIRST_FLAG_PICTURE: usize = FIRST_ICON_PICTURE + ICON_SPRITE_COUNT;
const BACKGROUND_TILE_PICTURE: usize = FIRST_FLAG_PICTURE + FLAG_ART_COUNT;
const ROUTE_PANEL_PICTURE: usize = BACKGROUND_TILE_PICTURE + 1;

/// A picture to cut from a sheet: its number in the original's table, where it is on the
/// sheet, and how far left of its corner its hot spot goes, where it is moved.
#[derive(Clone, Copy)]
struct SheetCut {
    picture: usize,
    place: SheetPlace,
    hot_spot_across: Option<i16>,
}

impl SheetCut {
    const fn new(picture: usize, x: i16, y: i16, width: i16, height: i16) -> SheetCut {
        SheetCut {
            picture,
            place: SheetPlace {
                x,
                y,
                width,
                height,
            },
            hot_spot_across: None,
        }
    }

    const fn with_hot_spot(self, across: i16) -> SheetCut {
        SheetCut {
            hot_spot_across: Some(across),
            ..self
        }
    }
}

/// A row of pictures of one size side by side on a sheet, numbered one after another.
struct PictureRow {
    first_picture: usize,
    count: usize,
    left: i16,
    top: i16,
    width: i16,
    height: i16,
    see_through: i16,
}

/// The grounds, each cut where it is on the main sheet, in the order they are cut. Three
/// copies of each of the first eight grounds are kept.
const GROUND_PLACES: [(usize, i16, i16); 27] = [
    (0, 0x12, 0x27),
    (8, 0x12, 0x27),
    (16, 0x12, 0x27),
    (1, 0x33, 0x27),
    (9, 0x33, 0x48),
    (17, 0x33, 0x48),
    (2, 0x54, 0x27),
    (10, 0x54, 0x27),
    (18, 0x54, 0x27),
    (3, 0x75, 0x27),
    (11, 0x75, 0x27),
    (19, 0x75, 0x27),
    (4, 0x96, 0x27),
    (12, 0x96, 0x27),
    (20, 0x96, 0x27),
    (5, 0xb7, 0x27),
    (13, 0xb7, 0x27),
    (21, 0xb7, 0x27),
    (6, 0xd8, 0x27),
    (14, 0xd8, 0x27),
    (22, 0xd8, 0x27),
    (7, 0xf9, 0x27),
    (15, 0xf9, 0x27),
    (23, 0xf9, 0x27),
    (24, 0x141, 0x27),
    (25, 0x141, 0x48),
    (26, 0x141, 0x69),
];

/// Where the colour of each ground and of two more kinds of terrain is read off the main
/// sheet.
const TERRAIN_COLOUR_PLACES: [(usize, i16, i16); 29] = [
    (0, 0x22, 0x37),
    (8, 0x22, 0x37),
    (16, 0x22, 0x37),
    (1, 0x43, 0x37),
    (9, 0x43, 0x37),
    (17, 0x43, 0x37),
    (2, 0x64, 0x37),
    (10, 0x64, 0x37),
    (18, 0x64, 0x37),
    (3, 0x85, 0x37),
    (11, 0x85, 0x37),
    (19, 0x85, 0x37),
    (4, 0xa6, 0x37),
    (12, 0xa6, 0x37),
    (20, 0xa6, 0x37),
    (5, 0xc7, 0x37),
    (13, 0xc7, 0x37),
    (21, 0xc7, 0x37),
    (6, 0xe8, 0x37),
    (14, 0xe8, 0x37),
    (22, 0xe8, 0x37),
    (7, 0x109, 0x37),
    (15, 0x109, 0x37),
    (23, 0x109, 0x37),
    (24, 0x141, 0x37),
    (25, 0x141, 0x58),
    (26, 0x141, 0x79),
    (27, 0x3e, 0x135),
    (28, 0x18, 0x159),
];

/// The six rows of terrain pictures, all but the last full.
const TERRAIN_ROWS: [PictureRow; 6] = [
    terrain_row(0, 16, SEE_THROUGH),
    terrain_row(1, 16, SEE_THROUGH),
    terrain_row(2, 16, SEE_THROUGH_OF_THE_THIRD_ROW),
    terrain_row(3, 16, SEE_THROUGH),
    terrain_row(4, 16, SEE_THROUGH),
    terrain_row(5, 9, SEE_THROUGH),
];

const fn terrain_row(row: usize, count: usize, see_through: i16) -> PictureRow {
    const FIRST_PICTURE: usize = FIRST_TERRAIN_PICTURE + 1;
    const PICTURES_IN_A_FULL_ROW: usize = 16;
    const LEFT: i16 = 7;
    const TOP: i16 = 0xe8;
    PictureRow {
        first_picture: FIRST_PICTURE + row * PICTURES_IN_A_FULL_ROW,
        count,
        left: LEFT,
        top: TOP + row as i16 * (PICTURE_SIZE + LINE_BETWEEN_PICTURES),
        width: PICTURE_SIZE,
        height: PICTURE_SIZE,
        see_through,
    }
}

/// Terrain pictures cut after the rows, beside the last of them.
const TERRAIN_AFTER_THE_ROWS: [SheetCut; 8] = [
    SheetCut::new(172, 0x177, 0x1b6, 0x20, 0x20),
    SheetCut::new(173, 0x1a0, 0x1b6, 0x20, 0x20),
    SheetCut::new(174, 0x1c6, 0x1b6, 0x20, 0x20),
    SheetCut::new(175, 0x1ee, 0x1b6, 0x20, 0x20),
    SheetCut::new(168, 0x177, 0x191, 0x20, 0x20),
    SheetCut::new(169, 0x19f, 0x191, 0x20, 0x20),
    SheetCut::new(170, 0x1c6, 0x191, 0x20, 0x20),
    SheetCut::new(171, 0x1ee, 0x191, 0x20, 0x20),
];

/// The parts each of some grounds is drawn under, to make the overlays.
const OVERLAY_PARTS: [SheetCut; 4] = [
    SheetCut::new(132, 0x229, 0x18, 0x20, 0x20),
    SheetCut::new(133, 0x229, 0x39, 0x20, 0x20),
    SheetCut::new(134, 0x229, 0x5a, 0x20, 0x20),
    SheetCut::new(135, 0x229, 0x7b, 0x20, 0x20),
];

/// The grounds the overlays are made over, four overlays each, one with each part.
const OVERLAID_GROUNDS: [usize; 11] = [0, 1, 2, 3, 4, 5, 6, 7, 24, 25, 26];

/// Terrain pictures cut after the overlays are made.
const TERRAIN_AFTER_THE_OVERLAYS: [SheetCut; 20] = [
    SheetCut::new(117, 0xe9, 0xbd, 0x20, 0x20),
    SheetCut::new(118, 0x44, 0x9c, 0x20, 0x20),
    SheetCut::new(119, 0x65, 0x9c, 0x20, 0x20),
    SheetCut::new(120, 0x86, 0x9c, 0x20, 0x20),
    SheetCut::new(121, 0xa7, 0x9c, 0x20, 0x20),
    SheetCut::new(122, 0xc8, 0x9c, 0x20, 0x20),
    SheetCut::new(123, 0xe9, 0x9c, 0x20, 0x20),
    SheetCut::new(124, 0x12f, 0x9b, 0x20, 0x20),
    SheetCut::new(125, 0x65, 0xbd, 0x20, 0x20),
    SheetCut::new(126, 0x86, 0xbd, 0x20, 0x20),
    SheetCut::new(127, 0xa7, 0xbd, 0x20, 0x20),
    SheetCut::new(129, 0x12f, 0xbc, 0x20, 0x20),
    SheetCut::new(130, 0x150, 0xbc, 0x20, 0x20),
    SheetCut::new(131, 0x171, 0xbc, 0x20, 0x20),
    SheetCut::new(177, 0x130, 0x18d, 0x20, 0x20),
    SheetCut::new(176, 0x248, 0xe8, 0x20, 0x20),
    SheetCut::new(178, 0x22b, 0x12a, 0x20, 0x20),
    SheetCut::new(179, 0x24c, 0x12a, 0x20, 0x20),
    SheetCut::new(180, 0x22b, 0x14b, 0x20, 0x20),
    SheetCut::new(181, 0x24c, 0x14b, 0x20, 0x20),
];

/// Where the four small backgrounds are, and the eight blocks of four small marks drawn
/// over them, each block a step to the right of the one before.
const SMALL_BACKGROUNDS_AT: (i16, i16) = (0x223, 0x1b2);
const SMALL_MARKS_AT: (i16, i16) = (7, 0x1b6);
const SMALL_MARK_BLOCK_STEP: i16 = 0x24;
const SMALL_BACKGROUND_COUNT: usize = PICTURES_IN_A_BLOCK;
const SMALL_MARK_COUNT: usize = 32;
/// A block of four small pictures, two across and two down, numbered clockwise from the
/// top left and cut row by row: which picture of the block, and how many pictures across
/// and down it is.
const PICTURES_IN_A_BLOCK: usize = 4;
const BLOCK_CUTS: [(usize, i16, i16); PICTURES_IN_A_BLOCK] =
    [(0, 0, 0), (1, 1, 0), (3, 0, 1), (2, 1, 1)];
/// Where the terrain pictures made of a small background and a mark go, one for each mark.
const FIRST_SMALL_PICTURE: usize = FIRST_TERRAIN_PICTURE + 109;

/// The icons, each with its hot spot where it is moved.
const ICONS: [SheetCut; 120] = [
    SheetCut::new(262, 0x297, 0x35, 0x20, 0x20),
    SheetCut::new(263, 0x297, 0xcb, 0x20, 0x20),
    SheetCut::new(264, 0x2b8, 0xaa, 0x20, 0x20),
    SheetCut::new(265, 0x297, 0xaa, 0x20, 0x20),
    SheetCut::new(272, 0x399, 0x156, 0x20, 0x20),
    SheetCut::new(273, 0x3ba, 0x156, 0x20, 0x20),
    SheetCut::new(274, 0x2d5, 0x136, 0x20, 0x20),
    SheetCut::new(275, 0x2f6, 0x136, 0x20, 0x20),
    SheetCut::new(329, 0x293, 0x111, 0x20, 0x20),
    SheetCut::new(330, 0x2b4, 0x111, 0x20, 0x20),
    SheetCut::new(331, 0x2d5, 0x111, 0x20, 0x20),
    SheetCut::new(316, 0x341, 0xa8, 0x18, 0x20).with_hot_spot(-12),
    SheetCut::new(317, 0x35a, 0xa8, 0x18, 0x20).with_hot_spot(-12),
    SheetCut::new(318, 0x373, 0xa8, 0x13, 0x20).with_hot_spot(-10),
    SheetCut::new(319, 0x387, 0xa8, 0x12, 0x20).with_hot_spot(-9),
    SheetCut::new(324, 0x39a, 0xa8, 0x1c, 0x20).with_hot_spot(-14),
    SheetCut::new(385, 0x3be, 0xa8, 0x19, 0x20).with_hot_spot(-12),
    SheetCut::new(386, 0x3d8, 0xa8, 0x1a, 0x20).with_hot_spot(-13),
    SheetCut::new(279, 0x362, 0x17f, 0x20, 0x20),
    SheetCut::new(326, 0x2fa, 0x17f, 0x20, 0x20).with_hot_spot(-16),
    SheetCut::new(375, 0x292, 0x15a, 0x20, 0x20),
    SheetCut::new(376, 0x2b3, 0x15a, 0x20, 0x20),
    SheetCut::new(377, 0x2d4, 0x15a, 0x20, 0x20),
    SheetCut::new(378, 0x2f5, 0x15a, 0x20, 0x20),
    SheetCut::new(379, 0x316, 0x15a, 0x20, 0x20),
    SheetCut::new(284, 0x341, 0x60, 0x10, 0x20).with_hot_spot(-8),
    SheetCut::new(285, 0x352, 0x60, 0x16, 0x20).with_hot_spot(-11),
    SheetCut::new(286, 0x369, 0x60, 0x14, 0x20).with_hot_spot(-10),
    SheetCut::new(287, 0x37e, 0x60, 0x17, 0x20).with_hot_spot(-11),
    SheetCut::new(288, 0x396, 0x60, 0x16, 0x20).with_hot_spot(-11),
    SheetCut::new(289, 0x3ad, 0x60, 0x20, 0x20).with_hot_spot(-16),
    SheetCut::new(290, 0x3ce, 0x60, 0x1a, 0x20).with_hot_spot(-13),
    SheetCut::new(291, 0x3e9, 0x60, 0x14, 0x20).with_hot_spot(-10),
    SheetCut::new(292, 0x341, 0x81, 0x1c, 0x20).with_hot_spot(-14),
    SheetCut::new(293, 0x35e, 0x81, 0x12, 0x20).with_hot_spot(-9),
    SheetCut::new(294, 0x371, 0x81, 0x9, 0x20).with_hot_spot(-4),
    SheetCut::new(295, 0x37b, 0x81, 0x11, 0x20).with_hot_spot(-8),
    SheetCut::new(296, 0x38d, 0x81, 0x14, 0x20).with_hot_spot(-10),
    SheetCut::new(297, 0x3a2, 0x81, 0x16, 0x20).with_hot_spot(-11),
    SheetCut::new(298, 0x3b9, 0x81, 0x18, 0x20).with_hot_spot(-12),
    SheetCut::new(299, 0x3d2, 0x81, 0xd, 0x20).with_hot_spot(-6),
    SheetCut::new(300, 0x409, 0x60, 0x10, 0x20).with_hot_spot(-8),
    SheetCut::new(301, 0x41a, 0x60, 0x16, 0x20).with_hot_spot(-11),
    SheetCut::new(302, 0x431, 0x60, 0x14, 0x20).with_hot_spot(-10),
    SheetCut::new(303, 0x446, 0x60, 0x17, 0x20).with_hot_spot(-11),
    SheetCut::new(304, 0x45e, 0x60, 0x16, 0x20).with_hot_spot(-11),
    SheetCut::new(305, 0x475, 0x60, 0x20, 0x20).with_hot_spot(-16),
    SheetCut::new(306, 0x496, 0x60, 0x1a, 0x20).with_hot_spot(-13),
    SheetCut::new(307, 0x4b1, 0x60, 0x14, 0x20).with_hot_spot(-10),
    SheetCut::new(308, 0x409, 0x81, 0x1c, 0x20).with_hot_spot(-14),
    SheetCut::new(309, 0x426, 0x81, 0x12, 0x20).with_hot_spot(-9),
    SheetCut::new(310, 0x439, 0x81, 0x9, 0x20).with_hot_spot(-4),
    SheetCut::new(311, 0x443, 0x81, 0x11, 0x20).with_hot_spot(-8),
    SheetCut::new(312, 0x455, 0x81, 0x14, 0x20).with_hot_spot(-10),
    SheetCut::new(313, 0x46a, 0x81, 0x16, 0x20).with_hot_spot(-11),
    SheetCut::new(314, 0x481, 0x81, 0x18, 0x20).with_hot_spot(-12),
    SheetCut::new(315, 0x49a, 0x81, 0xd, 0x20).with_hot_spot(-6),
    SheetCut::new(267, 0x297, 0x61, 0x20, 0x20).with_hot_spot(-16),
    SheetCut::new(268, 0x2b8, 0x61, 0x20, 0x20).with_hot_spot(-16),
    SheetCut::new(269, 0x2d9, 0x61, 0x20, 0x20).with_hot_spot(-16),
    SheetCut::new(276, 0x2fa, 0x61, 0x20, 0x20).with_hot_spot(-16),
    SheetCut::new(277, 0x31b, 0x61, 0x20, 0x20).with_hot_spot(-16),
    SheetCut::new(270, 0x2d9, 0xaa, 0x20, 0x20).with_hot_spot(-16),
    SheetCut::new(271, 0x2d9, 0xcb, 0x20, 0x20).with_hot_spot(-16),
    SheetCut::new(327, 0x2fa, 0xcb, 0x20, 0x20).with_hot_spot(-16),
    SheetCut::new(278, 0x2d9, 0xec, 0x20, 0x20).with_hot_spot(-16),
    SheetCut::new(371, 0x342, 0xfa, 0xe, 0x20).with_hot_spot(-7),
    SheetCut::new(372, 0x351, 0xfa, 0x12, 0x20).with_hot_spot(-9),
    SheetCut::new(373, 0x364, 0xfa, 0x1e, 0x20).with_hot_spot(-15),
    SheetCut::new(374, 0x383, 0xfa, 0x1e, 0x20).with_hot_spot(-15),
    SheetCut::new(387, 0x382, 0xd4, 0x14, 0x20).with_hot_spot(-10),
    SheetCut::new(388, 0x397, 0xd4, 0x1e, 0x20).with_hot_spot(-13),
    SheetCut::new(389, 0x3b6, 0xd4, 0x1f, 0x20).with_hot_spot(-15),
    SheetCut::new(390, 0x3d6, 0xd4, 0x12, 0x20).with_hot_spot(-9),
    SheetCut::new(391, 0x3e9, 0xd4, 0x1e, 0x20).with_hot_spot(-15),
    SheetCut::new(370, 0x350, 0xd4, 0x10, 0x20).with_hot_spot(-8),
    SheetCut::new(384, 0x424, 0xa8, 0x1a, 0x20),
    SheetCut::new(392, 0x2ce, 0xcb, 0xa, 0x8),
    SheetCut::new(380, 0x2b8, 0xcb, 0xa, 0x8),
    SheetCut::new(383, 0x2c3, 0xcb, 0xa, 0x8),
    SheetCut::new(381, 0x2b8, 0xd5, 0xa, 0x8),
    SheetCut::new(382, 0x2c3, 0xd5, 0xa, 0x8),
    SheetCut::new(361, 0x47a, 0xa9, 0x12, 0x20).with_hot_spot(-9),
    SheetCut::new(343, 0x33a, 0x36, 0x16, 0x20).with_hot_spot(-11),
    SheetCut::new(344, 0x351, 0x36, 0xd, 0x20).with_hot_spot(-6),
    SheetCut::new(345, 0x35f, 0x36, 0xd, 0x20).with_hot_spot(-6),
    SheetCut::new(346, 0x36d, 0x36, 0xd, 0x20).with_hot_spot(-6),
    SheetCut::new(347, 0x37b, 0x36, 0x10, 0x20).with_hot_spot(-8),
    SheetCut::new(348, 0x38c, 0x36, 0x11, 0x20).with_hot_spot(-8),
    SheetCut::new(349, 0x31f, 0x36, 0x17, 0x20).with_hot_spot(-11),
    SheetCut::new(350, 0x39e, 0x36, 0x12, 0x20).with_hot_spot(-9),
    SheetCut::new(351, 0x3b1, 0x36, 0x20, 0x20).with_hot_spot(-16),
    SheetCut::new(354, 0x3d2, 0x36, 0xe, 0x20).with_hot_spot(-7),
    SheetCut::new(353, 0x3e1, 0x36, 0xe, 0x20).with_hot_spot(-7),
    SheetCut::new(352, 0x3f0, 0x36, 0xe, 0x20).with_hot_spot(-7),
    SheetCut::new(355, 0x3ff, 0x36, 0x12, 0x20).with_hot_spot(-9),
    SheetCut::new(356, 0x412, 0x36, 0xe, 0x20).with_hot_spot(-7),
    SheetCut::new(357, 0x421, 0x36, 0x10, 0x20).with_hot_spot(-8),
    SheetCut::new(358, 0x432, 0x36, 0xe, 0x20).with_hot_spot(-7),
    SheetCut::new(359, 0x441, 0x36, 0xc, 0x20).with_hot_spot(-6),
    SheetCut::new(360, 0x44e, 0x36, 0xd, 0x20).with_hot_spot(-6),
    SheetCut::new(362, 0x45c, 0x36, 0xd, 0x20).with_hot_spot(-6),
    SheetCut::new(363, 0x46a, 0x36, 0xf, 0x20).with_hot_spot(-7),
    SheetCut::new(364, 0x47a, 0x36, 0x1e, 0x20).with_hot_spot(-15),
    SheetCut::new(365, 0x499, 0x36, 0x1d, 0x20).with_hot_spot(-14),
    SheetCut::new(366, 0x4b7, 0x36, 0x1e, 0x20).with_hot_spot(-15),
    SheetCut::new(367, 0x4d6, 0x36, 0xc, 0x20).with_hot_spot(-6),
    SheetCut::new(368, 0x4e3, 0x36, 0xc, 0x20).with_hot_spot(-6),
    SheetCut::new(369, 0x4f0, 0x36, 0xf, 0x20).with_hot_spot(-7),
    SheetCut::new(328, 0x361, 0xd4, 0xf, 0x20).with_hot_spot(-7),
    SheetCut::new(335, 0x48d, 0xcf, 0x10, 0x20).with_hot_spot(-8),
    SheetCut::new(336, 0x49e, 0xcf, 0x13, 0x20).with_hot_spot(-9),
    SheetCut::new(337, 0x4b2, 0xcf, 0x1d, 0x20).with_hot_spot(-15),
    SheetCut::new(338, 0x4d0, 0xcf, 0x1e, 0x20).with_hot_spot(-15),
    SheetCut::new(339, 0x4ef, 0xcf, 0xe, 0x20).with_hot_spot(-7),
    SheetCut::new(320, 0x4c1, 0xa9, 0xc, 0x20).with_hot_spot(-6),
    SheetCut::new(321, 0x4ce, 0xa9, 0xc, 0x20).with_hot_spot(-6),
    SheetCut::new(322, 0x4db, 0xa9, 0xd, 0x20).with_hot_spot(-6),
    SheetCut::new(323, 0x4e9, 0xa9, 0xe, 0x20).with_hot_spot(-7),
    SheetCut::new(280, 0x292, 0x17f, 0x20, 0x20),
];

/// The flags' pictures, in two rows.
const FLAG_ROWS: [PictureRow; 2] = [flag_row(0), flag_row(1)];

const fn flag_row(row: usize) -> PictureRow {
    const PICTURES_IN_A_ROW: usize = 9;
    const WIDTH: i16 = 0xc;
    const HEIGHT: i16 = 0xd;
    PictureRow {
        first_picture: FIRST_FLAG_PICTURE + row * PICTURES_IN_A_ROW,
        count: PICTURES_IN_A_ROW,
        left: 0x2d9,
        top: 0x1a0 + row as i16 * (HEIGHT + 1),
        width: WIDTH,
        height: HEIGHT,
        see_through: SEE_THROUGH,
    }
}

/// The original's `init_sprites`: cuts every picture the game draws out of its sheets, reads
/// the colours of the terrain off them, makes the overlays and the small terrain pictures
/// by drawing parts together, and then makes the edges and the water pictures.
pub fn init_sprites(game: &mut Game, host: &mut (impl Drawing + WindowSystem)) {
    let mut port = Port::default();
    grport_ctor(&mut port);
    let mut small_backgrounds = [Sprite::EMPTY; SMALL_BACKGROUND_COUNT];
    let mut small_marks = [Sprite::EMPTY; SMALL_MARK_COUNT];

    load_sheet(game, host, &MAIN_SHEET);
    cut_grounds(game, host);
    read_terrain_colours(game, host);
    for row in &TERRAIN_ROWS {
        cut_row(game, host, row);
    }
    cut_pictures(game, host, &TERRAIN_AFTER_THE_ROWS, SEE_THROUGH);
    cut_pictures(game, host, &OVERLAY_PARTS, SEE_THROUGH_OF_PARTS);
    host.init_port_sized(&mut port, PICTURE_SIZE, PICTURE_SIZE);
    make_overlays(game, host, &port);
    cut_pictures(game, host, &TERRAIN_AFTER_THE_OVERLAYS, SEE_THROUGH);
    cut_small_parts(game, host, &mut small_backgrounds, &mut small_marks);
    host.init_port_sized(&mut port, SMALL_PICTURE_SIZE, SMALL_PICTURE_SIZE);
    make_small_terrain(game, host, &port, &small_backgrounds, &small_marks);
    cut_pictures(game, host, &ICONS, SEE_THROUGH);
    for row in &FLAG_ROWS {
        cut_row(game, host, row);
    }
    host.unlock_port(&mut game.sprite_sheet);

    load_sheet(game, host, &BACKGROUND_SHEET);
    cut_background_tile(game, host);
    host.unlock_port(&mut game.sprite_sheet);

    load_sheet(game, host, &ROUTE_PANEL_SHEET);
    cut_route_panel(game, host);
    grport_init_wh_1008_d6e7(host, &mut game.sprite_sheet);

    init_cloak_sprites(game, host);
    init_water_sprites(game, host);
    for picture in small_backgrounds.iter_mut().chain(&mut small_marks).rev() {
        host.dispose_sprite(picture);
    }
    host.dispose_port(&mut port);
}

fn cut_grounds(game: &mut Game, host: &mut (impl Drawing + WindowSystem)) {
    for (ground, x, y) in GROUND_PLACES {
        let place = square_at(x, y, PICTURE_SIZE);
        cut_picture(game, host, ground, SEE_THROUGH, place);
    }
}

fn read_terrain_colours(game: &mut Game, host: &mut impl Drawing) {
    for (terrain, x, y) in TERRAIN_COLOUR_PLACES {
        game.terrain_colours[terrain] = host.color_at(&game.sprite_sheet, x, y);
    }
}

fn cut_small_parts(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    backgrounds: &mut [Sprite; SMALL_BACKGROUND_COUNT],
    marks: &mut [Sprite; SMALL_MARK_COUNT],
) {
    cut_block(game, host, backgrounds, SMALL_BACKGROUNDS_AT);
    let (first_left, top) = SMALL_MARKS_AT;
    let blocks = marks.as_chunks_mut::<PICTURES_IN_A_BLOCK>().0;
    for (block_number, block) in blocks.iter_mut().enumerate() {
        let left = first_left + block_number as i16 * SMALL_MARK_BLOCK_STEP;
        cut_block(game, host, block, (left, top));
    }
}

fn load_sheet(game: &mut Game, host: &mut impl Drawing, sheet: &Sheet) {
    host.load_picture(
        &mut game.sprite_sheet,
        sheet.picture,
        sheet.first_colour,
        sheet.colour_count,
        GAME_PALETTE_AT,
    );
    host.lock_port(&mut game.sprite_sheet);
}

fn square_at(x: i16, y: i16, size: i16) -> SheetPlace {
    SheetPlace {
        x,
        y,
        width: size,
        height: size,
    }
}

fn cut_pictures(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem),
    cuts: &[SheetCut],
    see_through: i16,
) {
    for cut in cuts {
        cut_picture(game, host, cut.picture, see_through, cut.place);
        if let Some(across) = cut.hot_spot_across {
            host.set_hot_spot(numbered_picture(game, cut.picture), across, HOT_SPOT_DOWN);
        }
    }
}

fn cut_row(game: &mut Game, host: &mut (impl Drawing + WindowSystem), row: &PictureRow) {
    for place in 0..row.count {
        let x = row.left + place as i16 * (row.width + LINE_BETWEEN_PICTURES);
        let area = SheetPlace {
            x,
            y: row.top,
            width: row.width,
            height: row.height,
        };
        cut_picture(game, host, row.first_picture + place, row.see_through, area);
    }
}

fn cut_picture(
    game: &mut Game,
    host: &mut (impl Drawing + WindowSystem),
    number: usize,
    see_through: i16,
    place: SheetPlace,
) {
    let mut picture = *numbered_picture(game, number);
    sprite_extract_from_sheet(game, host, &mut picture, see_through, place);
    *numbered_picture(game, number) = picture;
}

/// Cuts a block of four small parts into `parts`, whose top left corner is at `corner`.
fn cut_block(
    game: &Game,
    host: &mut (impl Drawing + WindowSystem),
    parts: &mut [Sprite; PICTURES_IN_A_BLOCK],
    corner: (i16, i16),
) {
    let (left, top) = corner;
    let step = SMALL_PICTURE_SIZE + LINE_BETWEEN_PICTURES;
    for (part, across, down) in BLOCK_CUTS {
        let place = square_at(left + across * step, top + down * step, SMALL_PICTURE_SIZE);
        sprite_extract_from_sheet(game, host, &mut parts[part], SEE_THROUGH_OF_PARTS, place);
    }
}

fn make_overlays(game: &mut Game, host: &mut impl Drawing, port: &Port) {
    let mut overlay = FIRST_OVERLAY_PICTURE;
    for ground in OVERLAID_GROUNDS {
        for part in &OVERLAY_PARTS {
            host.draw_sprite(numbered_picture(game, ground), port, 0, 0);
            host.draw_sprite(numbered_picture(game, part.picture), port, 0, 0);
            cut_whole_port(game, host, port, overlay, PICTURE_SIZE);
            overlay += 1;
        }
    }
}

fn make_small_terrain(
    game: &mut Game,
    host: &mut impl Drawing,
    port: &Port,
    backgrounds: &[Sprite],
    marks: &[Sprite],
) {
    for (mark_number, mark) in marks.iter().enumerate() {
        for background in backgrounds {
            // BUG(1995) B101: every background is drawn and cut into the same picture.
            host.draw_sprite(background, port, 0, 0);
            host.draw_sprite(mark, port, 0, 0);
            let picture = FIRST_SMALL_PICTURE + mark_number;
            cut_whole_port(game, host, port, picture, SMALL_PICTURE_SIZE);
        }
    }
}

fn cut_whole_port(game: &mut Game, host: &mut impl Drawing, port: &Port, number: usize, size: i16) {
    let picture = numbered_picture(game, number);
    host.extract_sprite(picture, port, SEE_THROUGH as u8, 0, 0, size, size);
}

/// The background tile is all of its sheet but the first column and the last row.
fn cut_background_tile(game: &mut Game, host: &mut (impl Drawing + WindowSystem)) {
    let sheet = &game.sprite_sheet;
    let place = SheetPlace {
        x: 1,
        y: 0,
        width: port_width_1008_d707(sheet),
        height: port_height_1008_d720(sheet).wrapping_sub(1),
    };
    cut_picture(game, host, BACKGROUND_TILE_PICTURE, SEE_THROUGH, place);
}

fn cut_route_panel(game: &mut Game, host: &mut impl Drawing) {
    let sheet = game.sprite_sheet;
    let width = port_width_1008_d707(&sheet);
    let height = port_height_1008_d720(&sheet);
    let panel = numbered_picture(game, ROUTE_PANEL_PICTURE);
    host.extract_sprite(panel, &sheet, SEE_THROUGH as u8, 0, 0, width, height);
}

/// The picture numbered `number` in the original's one table of pictures.
fn numbered_picture(game: &mut Game, number: usize) -> &mut Sprite {
    match number {
        0..FIRST_TERRAIN_PICTURE => &mut game.map_art.bases[number],
        FIRST_TERRAIN_PICTURE..FIRST_OVERLAY_PICTURE => {
            &mut game.map_art.terrain[number - FIRST_TERRAIN_PICTURE]
        }
        FIRST_OVERLAY_PICTURE..FIRST_ICON_PICTURE => {
            &mut game.map_art.overlays[number - FIRST_OVERLAY_PICTURE]
        }
        FIRST_ICON_PICTURE..FIRST_FLAG_PICTURE => {
            &mut game.icon_sprites[number - FIRST_ICON_PICTURE]
        }
        FIRST_FLAG_PICTURE..BACKGROUND_TILE_PICTURE => {
            &mut game.flag_art[number - FIRST_FLAG_PICTURE]
        }
        BACKGROUND_TILE_PICTURE => &mut game.background_tile,
        ROUTE_PANEL_PICTURE => &mut game.route_panel_sprite,
        _ => panic!("`init_sprites` names picture {number}, past the table of pictures"),
    }
}
