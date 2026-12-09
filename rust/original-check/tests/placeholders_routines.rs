//! The routines that do nothing come back, in the original as here. They change nothing and
//! answer nothing, so there is nothing else to compare.

use colonization_rules::game::Game;
use colonization_rules::placeholders::{
    bottom_box, colony_screen, colony_win_draw_buttons, draw_colonists, draw_colony_map,
    draw_colony_ships, draw_market, draw_miscellaneous, empty_1008_1572, empty_1008_4bec,
    empty_1008_b346, empty_1008_b354, empty_1010_a7b9, empty_1010_bdc0, empty_1010_bdce,
    empty_1010_bddc, empty_1010_bdf8, empty_1010_be06, empty_1010_be14, empty_1010_be22,
    empty_1010_be30, empty_1010_be3e, empty_1010_be5a, empty_1010_be68, empty_1010_be76,
    empty_1010_be84, empty_1010_be92, empty_1010_bea0, empty_1010_beff, empty_1010_bf1b,
    empty_1010_bf29, empty_1010_bf37, empty_1010_d77c, empty_1010_d78a, empty_1010_d798,
    empty_1010_d7a6, empty_1010_d7b4, empty_1010_d7c2, empty_1010_d7d0, empty_1010_d7de,
    empty_1010_d7ec, empty_1010_e0c7, empty_1010_e0d5, empty_1010_e0e3, empty_1010_e0f1,
    empty_1010_e0ff, empty_1010_e10d, empty_1010_e11b, empty_1010_e129, empty_1010_e137,
    empty_1010_e180, empty_1010_e18e, empty_1010_e19c, empty_1010_e1aa, empty_1010_e1b8,
    empty_1018_410e, empty_1020_82b9, empty_1020_9a51, empty_1028_ccea, empty_1038_af70,
    empty_1038_af7e, empty_1038_afd4, empty_1038_b26f, empty_1040_7cf7, empty_1040_7d2d,
    empty_1040_7d3b, empty_1040_7d72, empty_1040_84e9, empty_1040_84f7, empty_1040_8505,
    empty_1040_a184, empty_1048_3a13, empty_1048_3a21, empty_1048_4ee9, empty_1048_5705,
    empty_1048_5713, empty_1048_5721, empty_1048_572f, empty_1048_5fd7, empty_1048_772d,
    empty_1048_773b, empty_1048_7749, empty_1048_d47d, empty_1050_6f21, empty_1060_08c1,
    europe_select_unit, main_screen_refresh, mini_win_change_scale, mode_dispatch, move_cursor,
    route_draw, scale_pair_by_4,
};
use original_check::assert_matches_original;

const FIRST_NUMBER: i16 = 7;
const SECOND_NUMBER: i16 = -2;
const CAME_BACK: [u8; 1] = [1];

fn assert_original_comes_back(routine: &str) {
    let mut oracle_input = Vec::new();
    for number in [FIRST_NUMBER, SECOND_NUMBER] {
        oracle_input.extend(number.to_le_bytes());
    }
    assert_matches_original(routine, &oracle_input, &CAME_BACK);
}

#[test]
fn routines_given_nothing_come_back() {
    empty_1008_1572();
    assert_original_comes_back("empty_1008_1572");
    empty_1008_4bec();
    assert_original_comes_back("empty_1008_4bec");
    empty_1008_b346();
    assert_original_comes_back("empty_1008_b346");
    empty_1008_b354();
    assert_original_comes_back("empty_1008_b354");
    empty_1010_a7b9();
    assert_original_comes_back("empty_1010_a7b9");
    empty_1010_bdc0();
    assert_original_comes_back("empty_1010_bdc0");
    empty_1010_bdce();
    assert_original_comes_back("empty_1010_bdce");
    empty_1010_bddc();
    assert_original_comes_back("empty_1010_bddc");
    empty_1010_be06();
    assert_original_comes_back("empty_1010_be06");
    empty_1010_be14();
    assert_original_comes_back("empty_1010_be14");
    empty_1010_be22();
    assert_original_comes_back("empty_1010_be22");
    empty_1010_be30();
    assert_original_comes_back("empty_1010_be30");
    empty_1010_be5a();
    assert_original_comes_back("empty_1010_be5a");
    empty_1010_be68();
    assert_original_comes_back("empty_1010_be68");
    empty_1010_be76();
    assert_original_comes_back("empty_1010_be76");
    empty_1010_be84();
    assert_original_comes_back("empty_1010_be84");
    empty_1010_be92();
    assert_original_comes_back("empty_1010_be92");
    empty_1010_bea0();
    assert_original_comes_back("empty_1010_bea0");
    empty_1010_beff();
    assert_original_comes_back("empty_1010_beff");
    empty_1010_bf1b();
    assert_original_comes_back("empty_1010_bf1b");
    empty_1010_bf29();
    assert_original_comes_back("empty_1010_bf29");
    empty_1010_d77c();
    assert_original_comes_back("empty_1010_d77c");
    empty_1010_d78a();
    assert_original_comes_back("empty_1010_d78a");
    empty_1010_d798();
    assert_original_comes_back("empty_1010_d798");
    empty_1010_d7a6();
    assert_original_comes_back("empty_1010_d7a6");
    empty_1010_d7b4();
    assert_original_comes_back("empty_1010_d7b4");
    empty_1010_d7c2();
    assert_original_comes_back("empty_1010_d7c2");
    empty_1010_d7d0();
    assert_original_comes_back("empty_1010_d7d0");
    empty_1010_d7de();
    assert_original_comes_back("empty_1010_d7de");
    empty_1010_d7ec();
    assert_original_comes_back("empty_1010_d7ec");
    empty_1010_e0c7();
    assert_original_comes_back("empty_1010_e0c7");
    empty_1010_e0d5();
    assert_original_comes_back("empty_1010_e0d5");
    empty_1010_e0e3();
    assert_original_comes_back("empty_1010_e0e3");
    empty_1010_e0f1();
    assert_original_comes_back("empty_1010_e0f1");
    empty_1010_e0ff();
    assert_original_comes_back("empty_1010_e0ff");
    empty_1010_e10d();
    assert_original_comes_back("empty_1010_e10d");
    empty_1010_e11b();
    assert_original_comes_back("empty_1010_e11b");
    empty_1010_e129();
    assert_original_comes_back("empty_1010_e129");
    empty_1010_e137();
    assert_original_comes_back("empty_1010_e137");
    empty_1010_e180();
    assert_original_comes_back("empty_1010_e180");
    empty_1010_e18e();
    assert_original_comes_back("empty_1010_e18e");
    empty_1010_e19c();
    assert_original_comes_back("empty_1010_e19c");
    empty_1010_e1aa();
    assert_original_comes_back("empty_1010_e1aa");
    empty_1010_e1b8();
    assert_original_comes_back("empty_1010_e1b8");
    empty_1018_410e();
    assert_original_comes_back("empty_1018_410e");
    empty_1020_82b9();
    assert_original_comes_back("empty_1020_82b9");
    empty_1020_9a51();
    assert_original_comes_back("empty_1020_9a51");
    empty_1028_ccea();
    assert_original_comes_back("empty_1028_ccea");
    empty_1038_af70();
    assert_original_comes_back("empty_1038_af70");
    empty_1038_afd4();
    assert_original_comes_back("empty_1038_afd4");
    empty_1038_b26f();
    assert_original_comes_back("empty_1038_b26f");
    empty_1040_7cf7();
    assert_original_comes_back("empty_1040_7cf7");
    empty_1040_7d2d();
    assert_original_comes_back("empty_1040_7d2d");
    empty_1040_7d72();
    assert_original_comes_back("empty_1040_7d72");
    empty_1040_84e9();
    assert_original_comes_back("empty_1040_84e9");
    empty_1040_84f7();
    assert_original_comes_back("empty_1040_84f7");
    empty_1040_8505();
    assert_original_comes_back("empty_1040_8505");
    empty_1048_3a13();
    assert_original_comes_back("empty_1048_3a13");
    empty_1048_3a21();
    assert_original_comes_back("empty_1048_3a21");
    empty_1048_4ee9();
    assert_original_comes_back("empty_1048_4ee9");
    empty_1048_5705();
    assert_original_comes_back("empty_1048_5705");
    empty_1048_5713();
    assert_original_comes_back("empty_1048_5713");
    empty_1048_5721();
    assert_original_comes_back("empty_1048_5721");
    empty_1048_572f();
    assert_original_comes_back("empty_1048_572f");
    empty_1048_5fd7();
    assert_original_comes_back("empty_1048_5fd7");
    empty_1048_772d();
    assert_original_comes_back("empty_1048_772d");
    empty_1048_773b();
    assert_original_comes_back("empty_1048_773b");
    empty_1048_7749();
    assert_original_comes_back("empty_1048_7749");
    empty_1048_d47d();
    assert_original_comes_back("empty_1048_d47d");
    empty_1050_6f21();
    assert_original_comes_back("empty_1050_6f21");
    empty_1060_08c1();
    assert_original_comes_back("empty_1060_08c1");
}

/// Every mode a byte can hold: the three that have a routine and all that have none.
#[test]
fn mode_dispatch_comes_back() {
    const NOT_USED: i16 = 0;
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for colony_mode in 0..=u8::MAX {
        oracle_input.extend(i16::from(colony_mode).to_le_bytes());
        oracle_input.extend(NOT_USED.to_le_bytes());
        let mut game = Game::blank();
        game.colony_mode = colony_mode;
        mode_dispatch(&game);
        ported_results.extend(CAME_BACK);
    }
    assert_matches_original("mode_dispatch", &oracle_input, &ported_results);
}

#[test]
fn scale_pair_by_4_comes_back() {
    scale_pair_by_4(FIRST_NUMBER, SECOND_NUMBER);
    assert_original_comes_back("scale_pair_by_4");
}

#[test]
fn named_routines_given_nothing_come_back() {
    europe_select_unit();
    assert_original_comes_back("europe_select_unit");
    main_screen_refresh();
    assert_original_comes_back("main_screen_refresh");
    route_draw();
    assert_original_comes_back("route_draw");
}

#[test]
fn routines_given_one_number_come_back() {
    empty_1010_bdf8(FIRST_NUMBER);
    assert_original_comes_back("empty_1010_bdf8");
    empty_1010_be3e(FIRST_NUMBER);
    assert_original_comes_back("empty_1010_be3e");
    empty_1040_a184(FIRST_NUMBER);
    assert_original_comes_back("empty_1040_a184");
    bottom_box(FIRST_NUMBER);
    assert_original_comes_back("bottom_box");
    draw_market(FIRST_NUMBER);
    assert_original_comes_back("draw_market");
    move_cursor(FIRST_NUMBER);
    assert_original_comes_back("move_cursor");
    mini_win_change_scale(FIRST_NUMBER);
    assert_original_comes_back("MiniWin_ChangeScale");
    draw_colonists(FIRST_NUMBER);
    assert_original_comes_back("draw_colonists");
    draw_colony_ships(FIRST_NUMBER);
    assert_original_comes_back("draw_colony_ships");
    draw_miscellaneous(FIRST_NUMBER);
    assert_original_comes_back("draw_miscellaneous");
    draw_colony_map(FIRST_NUMBER);
    assert_original_comes_back("draw_colony_map");
    colony_screen(FIRST_NUMBER);
    assert_original_comes_back("colony_screen");
}

#[test]
fn routines_given_two_numbers_come_back() {
    empty_1010_bf37(FIRST_NUMBER, SECOND_NUMBER);
    assert_original_comes_back("empty_1010_bf37");
    empty_1038_af7e(FIRST_NUMBER, SECOND_NUMBER);
    assert_original_comes_back("empty_1038_af7e");
    empty_1040_7d3b(FIRST_NUMBER, SECOND_NUMBER, SECOND_NUMBER, FIRST_NUMBER);
    assert_original_comes_back("empty_1040_7d3b");
    colony_win_draw_buttons(FIRST_NUMBER, SECOND_NUMBER);
    assert_original_comes_back("ColonyWin_DrawButtons");
}
