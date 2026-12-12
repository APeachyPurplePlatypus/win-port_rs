//! Runs original routines through the oracle program that this crate's build script compiles.

pub mod controls;
pub mod drawing_ports;
pub mod gif_codes;

use std::io::Write;
use std::process::{Command, Stdio};

const ORACLE_PROGRAM: &str = env!("ORIGINAL_ORACLE");
const DRAWING_ORACLE_PROGRAM: &str = env!("ORIGINAL_DRAWING_ORACLE");
/// The oracle reads the routine's name from a field of this size, padded with zeros.
const ROUTINE_NAME_BYTES: usize = 48;

/// Runs `routine` of the original game over `cases` and returns its results, both as the
/// fixed-size records described beside that routine in `oracle/oracle.c`.
///
/// Panics when the oracle cannot be run or does not know the routine.
pub fn run_original_routine(routine: &str, cases: &[u8]) -> Vec<u8> {
    run_oracle_program(ORACLE_PROGRAM, routine, cases)
}

fn run_oracle_program(oracle_program: &str, routine: &str, cases: &[u8]) -> Vec<u8> {
    let mut oracle = Command::new(oracle_program)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap_or_else(|error| panic!("could not start the oracle {oracle_program}: {error}"));

    let mut oracle_input = oracle.stdin.take().expect("the oracle's input is piped");
    let request = oracle_request(routine, cases);
    let sender = std::thread::spawn(move || oracle_input.write_all(&request));

    let finished = oracle
        .wait_with_output()
        .unwrap_or_else(|error| panic!("the oracle did not finish `{routine}`: {error}"));
    sender
        .join()
        .expect("the thread sending cases does not panic")
        .unwrap_or_else(|error| panic!("could not send the cases for `{routine}`: {error}"));
    assert!(
        finished.status.success(),
        "the oracle failed on `{routine}` ({}); is the routine in oracle.c?",
        finished.status
    );
    finished.stdout
}

fn oracle_request(routine: &str, cases: &[u8]) -> Vec<u8> {
    assert!(
        routine.len() < ROUTINE_NAME_BYTES,
        "the routine name `{routine}` does not fit the oracle's {ROUTINE_NAME_BYTES}-byte name field"
    );
    let mut request = vec![0u8; ROUTINE_NAME_BYTES];
    request[..routine.len()].copy_from_slice(routine.as_bytes());
    request.extend_from_slice(cases);
    request
}

/// Fails the test unless the original `routine`, run over `oracle_input`, gives exactly
/// `ported_results`.
pub fn assert_matches_original(routine: &str, oracle_input: &[u8], ported_results: &[u8]) {
    let original_results = run_original_routine(routine, oracle_input);
    assert_same_results(routine, &original_results, ported_results);
}

/// As [`assert_matches_original`], for a routine of the drawing library, which runs in an
/// oracle of its own.
pub fn assert_drawing_matches_original(routine: &str, oracle_input: &[u8], ported_results: &[u8]) {
    let original_results = run_oracle_program(DRAWING_ORACLE_PROGRAM, routine, oracle_input);
    assert_same_results(routine, &original_results, ported_results);
}

fn assert_same_results(routine: &str, original_results: &[u8], ported_results: &[u8]) {
    assert!(!ported_results.is_empty(), "`{routine}` was given no cases");
    assert_eq!(
        original_results.len(),
        ported_results.len(),
        "the oracle answered a different number of bytes for `{routine}`"
    );
    if let Some(first_difference) = first_differing_byte(original_results, ported_results) {
        panic!(
            "`{routine}` differs from the original at result byte {first_difference}: \
             the original gives {:#04x}, the port {:#04x}",
            original_results[first_difference], ported_results[first_difference]
        );
    }
}

fn first_differing_byte(original_results: &[u8], ported_results: &[u8]) -> Option<usize> {
    original_results
        .iter()
        .zip(ported_results)
        .position(|(original, ported)| original != ported)
}

/// Salts for [`pattern_byte`], one per table the oracle fills. They match `oracle/oracle.c`.
pub const UNIT_PATTERN_SALT: usize = 7;
pub const NATION_PATTERN_SALT: usize = 101;
pub const TRIBE_PATTERN_SALT: usize = 53;

const PATTERN_STEP: usize = 31;
const PATTERN_MODULUS: usize = 251;

/// The byte the oracle puts at `position` of a table it fills for routines that only read it:
/// every byte depends on where it is, so reading the wrong one shows.
pub fn pattern_byte(position: usize, salt: usize) -> u8 {
    ((position * PATTERN_STEP + salt) % PATTERN_MODULUS) as u8
}
