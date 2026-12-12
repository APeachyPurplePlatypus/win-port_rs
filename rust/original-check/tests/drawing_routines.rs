//! The sizes of fonts, drawing ports and pictures are the same as in the original.

use colonization_rules::drawing::{
    font_height_1010_e73d, font_height_1038_8739, font_height_1040_44cf, font_height_1040_a8c4,
    font_height_1050_9106, font_height_1058_be4f, font_height_1060_695e, port_height_1008_d720,
    port_height_1008_db11, port_height_1010_2a80, port_height_1010_e3c7, port_height_1010_ebed,
    port_height_1030_e959, port_height_1030_ef01, port_height_1040_abc7, port_height_1048_d7c5,
    port_height_1048_d86c, port_height_1050_8ba9, port_height_1050_9247, port_height_1058_bd14,
    port_height_1058_c045, port_height_1060_65e3, port_height_1060_699d, port_height_1060_86e2,
    port_height_1060_ab38, port_height_1060_af15, port_height_1068_9886, port_height_1068_df70,
    port_height_1068_e530, port_width_1008_d707, port_width_1008_daf2, port_width_1010_2a67,
    port_width_1010_2ba0, port_width_1010_e3a8, port_width_1010_ebd4, port_width_1030_e93a,
    port_width_1030_eee8, port_width_1040_abae, port_width_1048_d4f6, port_width_1048_d853,
    port_width_1050_8b8a, port_width_1050_922e, port_width_1058_bcfb, port_width_1058_be8e,
    port_width_1060_65ca, port_width_1060_6886, port_width_1060_86c9, port_width_1060_ab1f,
    port_width_1060_aef6, port_width_1068_df51, port_width_1068_e517, sprite_height_1010_e681,
    sprite_height_1038_8752, sprite_height_1058_c24c, sprite_height_1060_69bc,
    sprite_height_1060_8842, sprite_height_1060_aafc, sprite_width_1010_e60f,
    sprite_width_1038_86f0, sprite_width_1048_e0ee, sprite_width_1050_83f9, sprite_width_1058_c203,
    sprite_width_1060_60c4, sprite_width_1060_881f, sprite_width_1060_aad9, Font, Port, Sprite,
};
use colonization_rules::screen_area::Rect;
use colonization_rules::window_ref::WindowRef;
use original_check::assert_matches_original;

/// Nothing, small sizes, the ends of a byte and the ends of the 16-bit range.
const SIZES: [i16; 10] = [0, 1, 12, 255, 256, 640, 32_767, -1, -256, -32_768];

fn assert_font_matches(routine: &str, ported_routine: fn(&Font) -> i16) {
    const HANDLE: i16 = 0x1234;

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for height in SIZES {
        for number in [HANDLE, height] {
            oracle_input.extend(number.to_le_bytes());
        }
        ported_results.extend(
            ported_routine(&Font {
                handle: HANDLE,
                height,
            })
            .to_le_bytes(),
        );
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

/// Every pair of sizes, so a port's width is never taken for its height.
fn assert_port_matches(routine: &str, ported_routine: fn(&Port) -> i16) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for width in SIZES {
        for height in SIZES {
            for number in [width, height] {
                oracle_input.extend(number.to_le_bytes());
            }
            ported_results.extend(
                ported_routine(&Port {
                    width,
                    height,
                    window: WindowRef::NONE,
                    ..Port::default()
                })
                .to_le_bytes(),
            );
        }
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

/// Areas of every size that fits 16 bits, from near edges across the range, inside bounds
/// that are never the same as the area.
///
/// Left out: edges further apart than 16 bits can say, where the original's distance wraps
/// and the oracle's, kept in 32 bits, does not.
fn assert_sprite_matches(routine: &str, ported_routine: fn(&Sprite) -> i16) {
    const NEAR_EDGES: [i16; 5] = [-16_000, -1, 0, 7, 16_000];
    const DISTANCES: [i16; 7] = [-16_000, -2, -1, 0, 1, 2, 16_000];
    const BOUNDS_SHIFT: i16 = 3;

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
                    let bounds = Rect {
                        left: top - BOUNDS_SHIFT,
                        top: left + BOUNDS_SHIFT,
                        right: top + height + 2 * BOUNDS_SHIFT,
                        bottom: left + width - 2 * BOUNDS_SHIFT,
                    };
                    for edges in [bounds, area] {
                        for edge in [edges.left, edges.top, edges.right, edges.bottom] {
                            oracle_input.extend(edge.to_le_bytes());
                        }
                    }
                    ported_results.extend(
                        ported_routine(&Sprite {
                            bounds,
                            area,
                            ..Sprite::EMPTY
                        })
                        .to_le_bytes(),
                    );
                }
            }
        }
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

macro_rules! size_tests {
    ($assert_matches:ident: $($routine:ident)*) => {$(
        mod $routine {
            #[test]
            fn matches_the_original() {
                super::$assert_matches(stringify!($routine), super::$routine);
            }
        }
    )*};
}

size_tests! { assert_font_matches: font_height_1010_e73d font_height_1038_8739 font_height_1040_44cf font_height_1040_a8c4 font_height_1050_9106 font_height_1058_be4f font_height_1060_695e }
size_tests! { assert_port_matches: port_width_1008_d707 port_width_1008_daf2 port_width_1010_2a67 port_width_1010_2ba0 port_width_1010_e3a8 port_width_1010_ebd4 port_width_1030_e93a port_width_1030_eee8 port_width_1040_abae port_width_1048_d4f6 port_width_1048_d853 port_width_1050_8b8a port_width_1050_922e port_width_1058_bcfb port_width_1058_be8e port_width_1060_65ca port_width_1060_6886 port_width_1060_86c9 port_width_1060_ab1f port_width_1060_aef6 port_width_1068_df51 port_width_1068_e517 port_height_1008_d720 port_height_1008_db11 port_height_1010_2a80 port_height_1010_e3c7 port_height_1010_ebed port_height_1030_e959 port_height_1030_ef01 port_height_1040_abc7 port_height_1048_d7c5 port_height_1048_d86c port_height_1050_8ba9 port_height_1050_9247 port_height_1058_bd14 port_height_1058_c045 port_height_1060_65e3 port_height_1060_699d port_height_1060_86e2 port_height_1060_ab38 port_height_1060_af15 port_height_1068_9886 port_height_1068_df70 port_height_1068_e530 }
size_tests! { assert_sprite_matches: sprite_width_1010_e60f sprite_width_1038_86f0 sprite_width_1048_e0ee sprite_width_1050_83f9 sprite_width_1058_c203 sprite_width_1060_60c4 sprite_width_1060_881f sprite_width_1060_aad9 sprite_height_1010_e681 sprite_height_1038_8752 sprite_height_1058_c24c sprite_height_1060_69bc sprite_height_1060_8842 sprite_height_1060_aafc }
