//! The routine a window calls for each thing that happens to it is named and cleared as in
//! the original.

use colonization_rules::event_table::*;
use colonization_rules::window_making_copies::*;
use original_check::assert_matches_original;

type Setter = fn(&mut EventTable, Handler) -> Handler;
type Clearing = fn(&mut EventTable);

const SETTERS: [(&str, Setter); 59] = [
    ("set_on_char", set_on_char),
    ("set_on_close_1010_e883", set_on_close_1010_e883),
    ("set_on_close_1040_a7bc", set_on_close_1040_a7bc),
    ("set_on_close_1048_df3e", set_on_close_1048_df3e),
    ("set_on_close_1050_8ef2", set_on_close_1050_8ef2),
    ("set_on_close_1058_b9cf", set_on_close_1058_b9cf),
    ("set_on_close_1060_6726", set_on_close_1060_6726),
    ("set_on_keydown_1010_2a1b", set_on_keydown_1010_2a1b),
    ("set_on_keydown_1010_e36f", set_on_keydown_1010_e36f),
    ("set_on_keydown_1020_ab92", set_on_keydown_1020_ab92),
    ("set_on_keydown_1038_e240", set_on_keydown_1038_e240),
    ("set_on_keydown_1040_abfe", set_on_keydown_1040_abfe),
    ("set_on_keydown_1048_dceb", set_on_keydown_1048_dceb),
    ("set_on_keydown_1058_c307", set_on_keydown_1058_c307),
    ("set_on_keydown_1060_629f", set_on_keydown_1060_629f),
    ("set_on_keydown_1060_867d", set_on_keydown_1060_867d),
    (
        "set_on_keydown_after_1008_da94",
        set_on_keydown_after_1008_da94,
    ),
    (
        "set_on_keydown_after_1010_2cdd",
        set_on_keydown_after_1010_2cdd,
    ),
    (
        "set_on_keydown_after_1040_ab75",
        set_on_keydown_after_1040_ab75,
    ),
    (
        "set_on_keydown_after_1050_8544",
        set_on_keydown_after_1050_8544,
    ),
    (
        "set_on_keydown_after_1058_bc70",
        set_on_keydown_after_1058_bc70,
    ),
    (
        "set_on_keydown_after_1060_675f",
        set_on_keydown_after_1060_675f,
    ),
    (
        "set_on_lbutton_down_1010_29e2",
        set_on_lbutton_down_1010_29e2,
    ),
    (
        "set_on_lbutton_down_1010_e7d8",
        set_on_lbutton_down_1010_e7d8,
    ),
    (
        "set_on_lbutton_down_1020_ab20",
        set_on_lbutton_down_1020_ab20,
    ),
    (
        "set_on_lbutton_down_1030_e522",
        set_on_lbutton_down_1030_e522,
    ),
    (
        "set_on_lbutton_down_1038_e060",
        set_on_lbutton_down_1038_e060,
    ),
    (
        "set_on_lbutton_down_1040_ac37",
        set_on_lbutton_down_1040_ac37,
    ),
    (
        "set_on_lbutton_down_1048_decc",
        set_on_lbutton_down_1048_decc,
    ),
    (
        "set_on_lbutton_down_1050_8eb9",
        set_on_lbutton_down_1050_8eb9,
    ),
    (
        "set_on_lbutton_down_1058_c2ce",
        set_on_lbutton_down_1058_c2ce,
    ),
    (
        "set_on_lbutton_down_1060_6203",
        set_on_lbutton_down_1060_6203,
    ),
    (
        "set_on_lbutton_down_1060_8644",
        set_on_lbutton_down_1060_8644,
    ),
    ("set_on_lbutton_up_1038_e099", set_on_lbutton_up_1038_e099),
    ("set_on_lbutton_up_1048_d9fc", set_on_lbutton_up_1048_d9fc),
    ("set_on_lclick_1008_da22", set_on_lclick_1008_da22),
    ("set_on_lclick_1010_2c6b", set_on_lclick_1010_2c6b),
    ("set_on_lclick_1040_ab03", set_on_lclick_1040_ab03),
    ("set_on_lclick_1048_da6c", set_on_lclick_1048_da6c),
    ("set_on_lclick_1050_8f80", set_on_lclick_1050_8f80),
    ("set_on_lclick_1058_bdb7", set_on_lclick_1058_bdb7),
    ("set_on_ldblclk", set_on_ldblclk),
    ("set_on_mousemove_1010_e7a1", set_on_mousemove_1010_e7a1),
    ("set_on_mousemove_1038_e126", set_on_mousemove_1038_e126),
    ("set_on_mousemove_1048_da35", set_on_mousemove_1048_da35),
    ("set_on_mousemove_1058_bf13", set_on_mousemove_1058_bf13),
    ("set_on_move", set_on_move),
    (
        "set_on_rbutton_down_1010_e811",
        set_on_rbutton_down_1010_e811,
    ),
    (
        "set_on_rbutton_down_1020_ab59",
        set_on_rbutton_down_1020_ab59,
    ),
    (
        "set_on_rbutton_down_1038_e0d2",
        set_on_rbutton_down_1038_e0d2,
    ),
    (
        "set_on_rbutton_down_1048_df05",
        set_on_rbutton_down_1048_df05,
    ),
    (
        "set_on_rbutton_down_1060_623c",
        set_on_rbutton_down_1060_623c,
    ),
    ("set_on_rclick_1008_da5b", set_on_rclick_1008_da5b),
    ("set_on_rclick_1010_2ca4", set_on_rclick_1010_2ca4),
    ("set_on_rclick_1040_ab3c", set_on_rclick_1040_ab3c),
    ("set_on_rclick_1050_8fb9", set_on_rclick_1050_8fb9),
    ("set_on_rclick_1058_bdf0", set_on_rclick_1058_bdf0),
    ("set_on_restore", set_on_restore),
    ("set_on_size", set_on_size),
];

const CLEARINGS: [(&str, Clearing); 13] = [
    ("ClearEventTable_1008_ea88", clear_event_table_1008_ea88),
    ("ClearEventTable_1010_3036", clear_event_table_1010_3036),
    ("ClearEventTable_1010_f196", clear_event_table_1010_f196),
    ("ClearEventTable_1020_b1d2", clear_event_table_1020_b1d2),
    ("ClearEventTable_1030_f353", clear_event_table_1030_f353),
    ("ClearEventTable_1038_8c71", clear_event_table_1038_8c71),
    ("ClearEventTable_1040_b461", clear_event_table_1040_b461),
    ("ClearEventTable_1048_ee9c", clear_event_table_1048_ee9c),
    ("ClearEventTable_1050_967e", clear_event_table_1050_967e),
    ("ClearEventTable_1058_c8a5", clear_event_table_1058_c8a5),
    ("ClearEventTable_1060_6d0a", clear_event_table_1060_6d0a),
    ("ClearEventTable_1060_8b2b", clear_event_table_1060_8b2b),
    ("ClearEventTable_1060_acb2", clear_event_table_1060_acb2),
];

const HANDLERS: [u32; 5] = [0, 1, 0x1008_e4e5, 0x8000_0000, u32::MAX];

/// A table with no routine named, one with the same routine for every event, and one
/// with a different routine for each.
fn tables() -> [EventTable; 3] {
    [
        EventTable::EMPTY,
        EventTable {
            handlers: [Handler(0x1010_2a1b); EVENT_COUNT],
        },
        EventTable {
            handlers: std::array::from_fn(|event| Handler(0x1038_0000 + 0x0101 * event as u32)),
        },
    ]
}

fn extend_with_table(bytes: &mut Vec<u8>, table: &EventTable) {
    for handler in table.handlers {
        bytes.extend(handler.0.to_le_bytes());
    }
}

#[test]
fn each_setter_matches_the_original() {
    for (routine, set_handler) in SETTERS {
        let mut oracle_input = Vec::new();
        let mut ported_results = Vec::new();
        for mut table in tables() {
            for given in HANDLERS {
                extend_with_table(&mut oracle_input, &table);
                oracle_input.extend(given.to_le_bytes());
                let before = set_handler(&mut table, Handler(given));
                ported_results.extend(before.0.to_le_bytes());
                extend_with_table(&mut ported_results, &table);
            }
        }
        assert_matches_original(routine, &oracle_input, &ported_results);
    }
}

fn assert_tables_left_as_the_original(routine: &str, change: Clearing) {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for mut table in tables() {
        extend_with_table(&mut oracle_input, &table);
        change(&mut table);
        extend_with_table(&mut ported_results, &table);
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn each_clearing_matches_the_original() {
    for (routine, clear) in CLEARINGS {
        assert_tables_left_as_the_original(routine, clear);
    }
}

#[test]
fn an_event_table_is_made_and_let_go_of_as_in_the_original() {
    assert_tables_left_as_the_original("EventTable_ctor_1008_e46f", event_table_ctor_1008_e46f);
    assert_tables_left_as_the_original("EventTable_dtor_1008_e4b1", event_table_dtor_1008_e4b1);
    assert_tables_left_as_the_original("EventTable_ctor_1010_2e09", event_table_ctor_1010_2e09);
    assert_tables_left_as_the_original("EventTable_ctor_1010_f11f", event_table_ctor_1010_f11f);
    assert_tables_left_as_the_original("EventTable_ctor_1020_b127", event_table_ctor_1020_b127);
    assert_tables_left_as_the_original("EventTable_ctor_1030_f2dd", event_table_ctor_1030_f2dd);
    assert_tables_left_as_the_original("EventTable_ctor_1038_8bd9", event_table_ctor_1038_8bd9);
    assert_tables_left_as_the_original("EventTable_ctor_1040_b3eb", event_table_ctor_1040_b3eb);
    assert_tables_left_as_the_original("EventTable_ctor_1048_ee5a", event_table_ctor_1048_ee5a);
    assert_tables_left_as_the_original("EventTable_ctor_1050_963c", event_table_ctor_1050_963c);
    assert_tables_left_as_the_original("EventTable_ctor_1058_c82f", event_table_ctor_1058_c82f);
    assert_tables_left_as_the_original("EventTable_ctor_1060_6ca7", event_table_ctor_1060_6ca7);
    assert_tables_left_as_the_original("EventTable_ctor_1060_8a29", event_table_ctor_1060_8a29);
    assert_tables_left_as_the_original("EventTable_ctor_1068_e690", event_table_ctor_1068_e690);
    assert_tables_left_as_the_original("EventTable_dtor_1010_2e4b", event_table_dtor_1010_2e4b);
    assert_tables_left_as_the_original("EventTable_dtor_1010_f0eb", event_table_dtor_1010_f0eb);
    assert_tables_left_as_the_original("EventTable_dtor_1020_b19e", event_table_dtor_1020_b19e);
    assert_tables_left_as_the_original("EventTable_dtor_1030_f31f", event_table_dtor_1030_f31f);
    assert_tables_left_as_the_original("EventTable_dtor_1038_8ff8", event_table_dtor_1038_8ff8);
    assert_tables_left_as_the_original("EventTable_dtor_1040_b42d", event_table_dtor_1040_b42d);
    assert_tables_left_as_the_original("EventTable_dtor_1048_ee26", event_table_dtor_1048_ee26);
    assert_tables_left_as_the_original("EventTable_dtor_1050_9518", event_table_dtor_1050_9518);
    assert_tables_left_as_the_original("EventTable_dtor_1058_c871", event_table_dtor_1058_c871);
    assert_tables_left_as_the_original("EventTable_dtor_1060_70a2", event_table_dtor_1060_70a2);
    assert_tables_left_as_the_original("EventTable_dtor_1060_8a6b", event_table_dtor_1060_8a6b);
    assert_tables_left_as_the_original("EventTable_dtor_1068_e6d2", event_table_dtor_1068_e6d2);
}
