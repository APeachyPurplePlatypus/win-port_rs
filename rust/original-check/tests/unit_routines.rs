//! The ported unit routines give the same results as the original ones.

use colonization_rules::host::MessageBoard;
use colonization_rules::nation::{EuropeanControls, NationControl};
use colonization_rules::ownership::set_owner;
use colonization_rules::pioneer::use_tools;
use colonization_rules::unit::{Unit, UNIT_RECORD_BYTES};
use colonization_rules::unit_table::UnitTable;
use original_check::run_original_routine;

const UNIT_UNDER_TEST: usize = 0;
const KIND_OFFSET: usize = 2;
const OWNER_AND_FLAGS_OFFSET: usize = 3;
const TOOLS_OFFSET: usize = 21;
const SPECIALTY_OFFSET: usize = 23;

#[derive(Default)]
struct RecordedMessages {
    shown_count: u8,
    last_argument: i16,
}

impl MessageBoard for RecordedMessages {
    fn show_message(&mut self, _text_key: &str, original_argument: i16) -> i16 {
        self.shown_count += 1;
        self.last_argument = original_argument;
        0
    }
}

/// A record whose every byte is different and non-zero, so a routine that touches a byte it
/// should not is caught.
fn distinctive_record() -> [u8; UNIT_RECORD_BYTES] {
    let mut record = [0u8; UNIT_RECORD_BYTES];
    for (offset, byte) in record.iter_mut().enumerate() {
        *byte = 0x41 + offset as u8;
    }
    record
}

fn table_holding(record: &[u8; UNIT_RECORD_BYTES]) -> UnitTable {
    let mut units = UnitTable::empty();
    units.records[UNIT_UNDER_TEST] = Unit::from_record_bytes(record);
    units.live_count = 1;
    units
}

struct UseToolsCase {
    record: [u8; UNIT_RECORD_BYTES],
    controls: EuropeanControls,
}

impl UseToolsCase {
    fn oracle_input(&self) -> Vec<u8> {
        let mut input = self.record.to_vec();
        input.extend(self.controls.iter().map(|control| control.0 as u8));
        input
    }

    fn ported_result(&self) -> Vec<u8> {
        let mut units = table_holding(&self.record);
        let mut messages = RecordedMessages::default();
        use_tools(&mut units, &self.controls, UNIT_UNDER_TEST, &mut messages);

        let mut result = units.records[UNIT_UNDER_TEST].to_record_bytes().to_vec();
        result.push(messages.shown_count);
        result.extend(messages.last_argument.to_le_bytes());
        result
    }
}

const UNIT_KINDS: [u8; 4] = [0, 2, 3, 23];
const SPECIALTIES: [u8; 4] = [0, 20, 24, 0xe8];
/// Each European nation, two native nations, and bytes with the upper flag bits set.
const OWNER_AND_FLAGS_BYTES: [u8; 9] = [0x00, 0x01, 0x02, 0x03, 0x04, 0x0b, 0x0f, 0xa0, 0xf3];
const CONTROLS: [NationControl; 3] = [
    NationControl::HUMAN,
    NationControl::COMPUTER,
    NationControl::DEFEATED,
];

fn use_tools_case(
    tools: u8,
    owner_and_flags: u8,
    kind: u8,
    specialty: u8,
    control: NationControl,
) -> UseToolsCase {
    let mut record = distinctive_record();
    record[KIND_OFFSET] = kind;
    record[OWNER_AND_FLAGS_OFFSET] = owner_and_flags;
    record[TOOLS_OFFSET] = tools;
    record[SPECIALTY_OFFSET] = specialty;
    UseToolsCase {
        record,
        controls: [control; 4],
    }
}

/// Every tools count, with every owner, for the unit kinds, specialties and players that
/// `use_tools` tells apart.
fn use_tools_cases() -> Vec<UseToolsCase> {
    let mut cases = Vec::new();
    for tools in 0..=u8::MAX {
        for owner_and_flags in OWNER_AND_FLAGS_BYTES {
            for kind in UNIT_KINDS {
                for specialty in SPECIALTIES {
                    cases.extend(CONTROLS.map(|control| {
                        use_tools_case(tools, owner_and_flags, kind, specialty, control)
                    }));
                }
            }
        }
    }
    cases
}

#[test]
fn use_tools_matches_the_original() {
    let cases = use_tools_cases();
    let oracle_input: Vec<u8> = cases.iter().flat_map(UseToolsCase::oracle_input).collect();
    let ported_results: Vec<u8> = cases.iter().flat_map(UseToolsCase::ported_result).collect();

    let original_results = run_original_routine("use_tools", &oracle_input);

    assert_eq!(
        original_results.len(),
        ported_results.len(),
        "the oracle answered every case"
    );
    assert!(
        original_results == ported_results,
        "use_tools differs from the original"
    );
}

/// Nations in range, and values outside it that the routine must mask the same way.
const NEW_OWNERS: [i16; 9] = [-1, 0, 1, 3, 4, 11, 15, 16, 0x1f2];

#[test]
fn set_owner_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for owner_and_flags in 0..=u8::MAX {
        for new_owner in NEW_OWNERS {
            let mut record = distinctive_record();
            record[OWNER_AND_FLAGS_OFFSET] = owner_and_flags;
            oracle_input.extend(record);
            oracle_input.extend(new_owner.to_le_bytes());

            let mut units = table_holding(&record);
            set_owner(&mut units, UNIT_UNDER_TEST, new_owner);
            ported_results.extend(units.records[UNIT_UNDER_TEST].to_record_bytes());
        }
    }

    let original_results = run_original_routine("set_owner", &oracle_input);

    assert_eq!(
        original_results.len(),
        ported_results.len(),
        "the oracle answered every case"
    );
    assert!(
        original_results == ported_results,
        "set_owner differs from the original"
    );
}
