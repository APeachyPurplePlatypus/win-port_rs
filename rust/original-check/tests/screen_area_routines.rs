//! The routines that measure an area of the screen give the same results as the original
//! ones.

use colonization_rules::screen_area::{
    rect_height_1008_d5ee, rect_height_1010_2ec7, rect_height_1010_ed8b, rect_height_1020_b03e,
    rect_height_1030_e9b2, rect_height_1038_8986, rect_height_1038_dfdc, rect_height_1040_aa80,
    rect_height_1048_d6ba, rect_height_1048_dae9, rect_height_1050_832b, rect_height_1058_bd4c,
    rect_height_1060_63d4, rect_height_1060_8b0b, rect_height_1060_aeaf, rect_width_1008_d5cf,
    rect_width_1010_2ea8, rect_width_1010_ed6c, rect_width_1020_b01f, rect_width_1030_e4e5,
    rect_width_1038_8967, rect_width_1038_dfbd, rect_width_1040_44e8, rect_width_1040_a903,
    rect_width_1048_d69b, rect_width_1048_daca, rect_width_1050_830c, rect_width_1058_bd2d,
    rect_width_1060_63b5, rect_width_1060_8865, rect_width_1060_ae90, Rect,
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
}
