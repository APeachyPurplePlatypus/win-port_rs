//! The routines that measure an area of the screen give the same results as the original
//! ones.

use colonization_rules::screen_area::{
    colony_mouse_area, compute_colony_cargo_box, compute_europe_cargo_box, europe_area_hit_region,
    europe_mouse_area, in_cargo_box, in_inbound_box, in_market_box, in_outbound_box, in_units_box,
    rect_height_1008_d5ee, rect_height_1010_2b81, rect_height_1010_2ec7, rect_height_1010_ed8b,
    rect_height_1020_ad08, rect_height_1020_b03e, rect_height_1030_e9b2, rect_height_1038_8986,
    rect_height_1038_dfdc, rect_height_1040_aa80, rect_height_1048_d6ba, rect_height_1048_dae9,
    rect_height_1050_832b, rect_height_1050_83da, rect_height_1058_bd4c, rect_height_1060_63d4,
    rect_height_1060_8906, rect_height_1060_8b0b, rect_height_1060_aeaf, rect_is_empty,
    rect_width_1008_d5cf, rect_width_1010_2b62, rect_width_1010_2ea8, rect_width_1010_ed6c,
    rect_width_1020_ace9, rect_width_1020_b01f, rect_width_1030_e4e5, rect_width_1038_87fa,
    rect_width_1038_8967, rect_width_1038_dfbd, rect_width_1040_44e8, rect_width_1040_a903,
    rect_width_1048_d69b, rect_width_1048_daca, rect_width_1050_830c, rect_width_1050_841c,
    rect_width_1058_bd2d, rect_width_1060_63b5, rect_width_1060_8865, rect_width_1060_88e7,
    rect_width_1060_ae90, Rect, ScreenBox,
};
use original_check::assert_matches_original;

const EDGES: [i16; 9] = [i16::MIN, -32_767, -300, -1, 0, 1, 7, 300, i16::MAX];

/// Every pair of edges, among them those that lie the wrong way round and those further
/// apart than 16 bits can say; the two edges the routine does not read take other numbers.
fn assert_measure_matches(routine: &str, ported_routine: fn(&Rect) -> i16) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for near_edge in EDGES {
        for far_edge in EDGES {
            for area in [
                Rect {
                    left: near_edge,
                    top: 11,
                    right: far_edge,
                    bottom: -5,
                },
                Rect {
                    left: -5,
                    top: near_edge,
                    right: 11,
                    bottom: far_edge,
                },
            ] {
                for edge in [area.left, area.top, area.right, area.bottom] {
                    oracle_input.extend(edge.to_le_bytes());
                }
                ported_results.extend(ported_routine(&area).to_le_bytes());
            }
        }
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

macro_rules! measure_tests {
    ($($test_name:ident: $routine:ident;)*) => {$(
        #[test]
        fn $test_name() {
            assert_measure_matches(stringify!($routine), $routine);
        }
    )*};
}

measure_tests! {
    rect_height_1008_d5ee_matches_the_original: rect_height_1008_d5ee;
    rect_height_1010_2ec7_matches_the_original: rect_height_1010_2ec7;
    rect_height_1010_ed8b_matches_the_original: rect_height_1010_ed8b;
    rect_height_1020_b03e_matches_the_original: rect_height_1020_b03e;
    rect_height_1030_e9b2_matches_the_original: rect_height_1030_e9b2;
    rect_height_1038_8986_matches_the_original: rect_height_1038_8986;
    rect_height_1038_dfdc_matches_the_original: rect_height_1038_dfdc;
    rect_height_1040_aa80_matches_the_original: rect_height_1040_aa80;
    rect_height_1048_d6ba_matches_the_original: rect_height_1048_d6ba;
    rect_height_1048_dae9_matches_the_original: rect_height_1048_dae9;
    rect_height_1050_832b_matches_the_original: rect_height_1050_832b;
    rect_height_1058_bd4c_matches_the_original: rect_height_1058_bd4c;
    rect_height_1060_63d4_matches_the_original: rect_height_1060_63d4;
    rect_height_1060_8b0b_matches_the_original: rect_height_1060_8b0b;
    rect_height_1060_aeaf_matches_the_original: rect_height_1060_aeaf;
    rect_width_1008_d5cf_matches_the_original: rect_width_1008_d5cf;
    rect_width_1010_2ea8_matches_the_original: rect_width_1010_2ea8;
    rect_width_1010_ed6c_matches_the_original: rect_width_1010_ed6c;
    rect_width_1020_b01f_matches_the_original: rect_width_1020_b01f;
    rect_width_1030_e4e5_matches_the_original: rect_width_1030_e4e5;
    rect_width_1038_8967_matches_the_original: rect_width_1038_8967;
    rect_width_1038_dfbd_matches_the_original: rect_width_1038_dfbd;
    rect_width_1040_44e8_matches_the_original: rect_width_1040_44e8;
    rect_width_1040_a903_matches_the_original: rect_width_1040_a903;
    rect_width_1048_d69b_matches_the_original: rect_width_1048_d69b;
    rect_width_1048_daca_matches_the_original: rect_width_1048_daca;
    rect_width_1050_830c_matches_the_original: rect_width_1050_830c;
    rect_width_1058_bd2d_matches_the_original: rect_width_1058_bd2d;
    rect_width_1060_63b5_matches_the_original: rect_width_1060_63b5;
    rect_width_1060_8865_matches_the_original: rect_width_1060_8865;
    rect_width_1060_ae90_matches_the_original: rect_width_1060_ae90;
    rect_width_1010_2b62_matches_the_original: rect_width_1010_2b62;
    rect_width_1020_ace9_matches_the_original: rect_width_1020_ace9;
    rect_width_1038_87fa_matches_the_original: rect_width_1038_87fa;
    rect_width_1050_841c_matches_the_original: rect_width_1050_841c;
    rect_width_1060_88e7_matches_the_original: rect_width_1060_88e7;
    rect_height_1010_2b81_matches_the_original: rect_height_1010_2b81;
    rect_height_1020_ad08_matches_the_original: rect_height_1020_ad08;
    rect_height_1050_83da_matches_the_original: rect_height_1050_83da;
    rect_height_1060_8906_matches_the_original: rect_height_1060_8906;
}

/// Every arrangement of edges whose distances fit 16 bits: far edges before, on and after
/// the near ones.
///
/// Left out: edges further apart than 16 bits can say, where the original's distance wraps
/// and the oracle's, kept in 32 bits, does not.
#[test]
fn rect_is_empty_matches_the_original() {
    const NEAR_EDGES: [i16; 5] = [-16_000, -1, 0, 7, 16_000];
    const DISTANCES: [i16; 7] = [-16_000, -2, -1, 0, 1, 2, 16_000];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for left in NEAR_EDGES {
        for top in NEAR_EDGES {
            for width in DISTANCES {
                for height in DISTANCES {
                    let area = Rect {
                        left,
                        top,
                        right: left + width,
                        bottom: top + height,
                    };
                    for edge in [area.left, area.top, area.right, area.bottom] {
                        oracle_input.extend(edge.to_le_bytes());
                    }
                    ported_results.push(u8::from(rect_is_empty(&area)));
                }
            }
        }
    }
    assert_matches_original("rect_is_empty", &oracle_input, &ported_results);
}

#[test]
fn rect_is_empty_works_the_width_out_in_16_bits() {
    let wide_past_16_bits = Rect {
        left: -20_000,
        top: 0,
        right: 20_000,
        bottom: 1,
    };
    assert!(rect_is_empty(&wide_past_16_bits));
}

/// Every hold a ship has, some it has not, and holds whose column wraps in 16 bits, which
/// the oracle's low 16 bits show as well.
fn assert_cargo_box_matches(routine: &str, ported_routine: fn(i16) -> ScreenBox) {
    const HOLDS: [i16; 14] = [-1365, -11, -1, 0, 1, 2, 3, 4, 5, 6, 100, 1354, 1355, 32_767];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for hold in HOLDS {
        oracle_input.extend(hold.to_le_bytes());
        let cargo_box = ported_routine(hold);
        for number in [cargo_box.x, cargo_box.y, cargo_box.width, cargo_box.height] {
            ported_results.extend(number.to_le_bytes());
        }
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn compute_colony_cargo_box_matches_the_original() {
    assert_cargo_box_matches("compute_colony_cargo_box", compute_colony_cargo_box);
}

#[test]
fn compute_europe_cargo_box_matches_the_original() {
    assert_cargo_box_matches("compute_europe_cargo_box", compute_europe_cargo_box);
}

/// Each number with the one before it and the one after it, and the ends of what 16 bits
/// hold: for an edge, a point short of it, on it and past it.
fn numbers_around(edges: [i16; 2]) -> Vec<i16> {
    let mut numbers = vec![i16::MIN, i16::MAX];
    for edge in edges {
        numbers.extend([edge - 1, edge, edge + 1]);
    }
    numbers.push(edges[0] + (edges[1] - edges[0]) / 2);
    numbers
}

struct PartOfScreen {
    left: i16,
    right: i16,
    top: i16,
    bottom: i16,
}

/// Points short of, on and past each edge of the part, in its middle and at the ends of
/// what 16 bits hold, every column with every row.
fn assert_part_matches(routine: &str, part: PartOfScreen, ported_routine: fn(i16, i16) -> bool) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for x in numbers_around([part.left, part.right]) {
        for y in numbers_around([part.top, part.bottom]) {
            oracle_input.extend(x.to_le_bytes());
            oracle_input.extend(y.to_le_bytes());
            ported_results.push(u8::from(ported_routine(x, y)));
        }
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn in_units_box_matches_the_original() {
    let part = PartOfScreen {
        left: 0x1bf,
        right: 0x280,
        top: 0x102,
        bottom: 0x195,
    };
    assert_part_matches("inUnitsBox", part, in_units_box);
}

#[test]
fn in_cargo_box_matches_the_original() {
    let part = PartOfScreen {
        left: 0x122,
        right: 0x1b0,
        top: 0x16e,
        bottom: 0x190,
    };
    assert_part_matches("inCargoBox", part, in_cargo_box);
}

#[test]
fn in_market_box_matches_the_original() {
    let part = PartOfScreen {
        left: 0x0,
        right: 0x262,
        top: 0x198,
        bottom: 0x1c9,
    };
    assert_part_matches("inMarketBox", part, in_market_box);
}

#[test]
fn in_inbound_box_matches_the_original() {
    let part = PartOfScreen {
        left: 0x8f,
        right: 0x11a,
        top: 0x102,
        bottom: 0x17b,
    };
    assert_part_matches("inInboundBox", part, in_inbound_box);
}

#[test]
fn in_outbound_box_matches_the_original() {
    let part = PartOfScreen {
        left: 0x2,
        right: 0x8d,
        top: 0x102,
        bottom: 0x17b,
    };
    assert_part_matches("inOutboundBox", part, in_outbound_box);
}

/// Every number that is an edge of some part of the screen, with the one before it and the
/// one after it, and the ends of what 16 bits hold.
fn numbers_around_every(edges: &[i16]) -> Vec<i16> {
    let mut numbers = vec![i16::MIN, i16::MAX];
    for edge in edges {
        numbers.extend([edge - 1, *edge, edge + 1]);
    }
    numbers
}

/// Every column short of, on and past an edge of a part, with every such row: each corner
/// of each part and each crossing of two parts' edges is among them.
fn assert_areas_match(
    routine: &str,
    column_edges: &[i16],
    row_edges: &[i16],
    ported_routine: fn(i16, i16) -> i16,
) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for x in numbers_around_every(column_edges) {
        for y in numbers_around_every(row_edges) {
            oracle_input.extend(x.to_le_bytes());
            oracle_input.extend(y.to_le_bytes());
            ported_results.extend(ported_routine(x, y).to_le_bytes());
        }
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn europe_mouse_area_matches_the_original() {
    const COLUMN_EDGES: [i16; 12] = [
        0, 0x262, 0x8f, 0x11a, 2, 0x8d, 0x11c, 0x1bf, 0x280, 0x122, 0x1b0, 0x160,
    ];
    const ROW_EDGES: [i16; 9] = [
        0x198, 0x1c9, 0x102, 0x17b, 0x192, 0x195, 0x16e, 0x190, 0x140,
    ];
    assert_areas_match(
        "EuropeMouseArea",
        &COLUMN_EDGES,
        &ROW_EDGES,
        europe_mouse_area,
    );
}

#[test]
fn colony_mouse_area_matches_the_original() {
    const COLUMN_EDGES: [i16; 12] = [
        0, 0x190, 0x262, 0x19e, 0x258, 0x1a8, 0x268, 0xf0, 0xf2, 0x19c, 0xfa, 0x194,
    ];
    const ROW_EDGES: [i16; 11] = [
        0, 0x109, 0x186, 0x1b8, 0x110, 0x183, 0x24, 0xe4, 0x184, 0x161, 0x80,
    ];
    assert_areas_match(
        "ColonyMouseArea",
        &COLUMN_EDGES,
        &ROW_EDGES,
        colony_mouse_area,
    );
}

/// The routine is given nothing and asks an empty routine about each area (B82), so one
/// question is all there is; it is asked twice to see the answer does not change.
#[test]
fn europe_area_hit_region_matches_the_original() {
    const ASKED: usize = 2;
    let ported_results: Vec<u8> = (0..ASKED)
        .flat_map(|_| europe_area_hit_region().to_le_bytes())
        .collect();
    assert_matches_original("europe_area_hit_region", &[0; ASKED], &ported_results);
}
