//! The numbered slots a message's text takes its names and numbers from.
//!
//! Before the game shows a message it stores the names and the numbers the message mentions;
//! the message's text says which slot goes where. The original compiles each of the two
//! storing routines into several of its code segments under different names.

const TERMINATOR: u8 = 0;

pub const NAME_SLOT_COUNT: usize = 7;
/// What one name slot holds, the name's terminator included.
pub const NAME_SLOT_BYTES: usize = 80;
pub const NUMBER_SLOT_COUNT: usize = 6;

/// What has been stored for the next message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MessageSlots {
    /// The name slots end to end: a name longer than its slot runs on into the next one.
    pub names: [u8; NAME_SLOT_COUNT * NAME_SLOT_BYTES],
    pub numbers: [i32; NUMBER_SLOT_COUNT],
}

impl MessageSlots {
    pub const EMPTY: MessageSlots = MessageSlots {
        names: [TERMINATOR; NAME_SLOT_COUNT * NAME_SLOT_BYTES],
        numbers: [0; NUMBER_SLOT_COUNT],
    };
}

/// The part of `text` before its first terminator, or all of it when it has none.
fn up_to_terminator(text: &[u8]) -> &[u8] {
    let length = text
        .iter()
        .position(|byte| *byte == TERMINATOR)
        .unwrap_or(text.len());
    &text[..length]
}

/// Copies `name` and a terminator to the start of a name slot.
///
/// Panics, naming `routine`, when the slot is not one of the seven or the copy would run past
/// the last slot: the original would write over whatever lies beside the slots, and no
/// routine has been shown to do so.
fn store_name(slots: &mut MessageSlots, slot: i16, name: &[u8], routine: &str) {
    assert!(
        (0..NAME_SLOT_COUNT as i16).contains(&slot),
        "{routine} writes name slot {slot} of {NAME_SLOT_COUNT}"
    );
    let name = up_to_terminator(name);
    let start = slot as usize * NAME_SLOT_BYTES;
    let terminator_position = start + name.len();
    assert!(
        terminator_position < slots.names.len(),
        "{routine} would write byte {terminator_position} of name slots that hold {}",
        slots.names.len()
    );
    slots.names[start..terminator_position].copy_from_slice(name);
    slots.names[terminator_position] = TERMINATOR;
}

/// The original's `set_name_slot`: stores a name for the next message. The name ends at its
/// first zero byte, or where `name` ends.
pub fn set_name_slot(slots: &mut MessageSlots, slot: i16, name: &[u8]) {
    store_name(slots, slot, name, "set_name_slot");
}

/// The original's `set_name_slot_1008_cdca`: [`set_name_slot`] as segment 1008 has it.
pub fn set_name_slot_1008_cdca(slots: &mut MessageSlots, slot: i16, name: &[u8]) {
    store_name(slots, slot, name, "set_name_slot_1008_cdca");
}

/// The original's `set_name_slot_1010_e658`: [`set_name_slot`] as segment 1010 has it.
pub fn set_name_slot_1010_e658(slots: &mut MessageSlots, slot: i16, name: &[u8]) {
    store_name(slots, slot, name, "set_name_slot_1010_e658");
}

/// The original's `set_name_slot_1018_b3f6`: [`set_name_slot`] as segment 1018 has it.
pub fn set_name_slot_1018_b3f6(slots: &mut MessageSlots, slot: i16, name: &[u8]) {
    store_name(slots, slot, name, "set_name_slot_1018_b3f6");
}

/// The original's `set_name_slot_1020_a94a`: [`set_name_slot`] as segment 1020 has it.
pub fn set_name_slot_1020_a94a(slots: &mut MessageSlots, slot: i16, name: &[u8]) {
    store_name(slots, slot, name, "set_name_slot_1020_a94a");
}

/// The original's `set_name_slot_1028_e412`: [`set_name_slot`] as segment 1028 has it.
pub fn set_name_slot_1028_e412(slots: &mut MessageSlots, slot: i16, name: &[u8]) {
    store_name(slots, slot, name, "set_name_slot_1028_e412");
}

/// The original's `set_name_slot_1038_8775`: [`set_name_slot`] as segment 1038 has it.
pub fn set_name_slot_1038_8775(slots: &mut MessageSlots, slot: i16, name: &[u8]) {
    store_name(slots, slot, name, "set_name_slot_1038_8775");
}

/// The original's `set_name_slot_1048_de36`: [`set_name_slot`] as segment 1048 has it.
pub fn set_name_slot_1048_de36(slots: &mut MessageSlots, slot: i16, name: &[u8]) {
    store_name(slots, slot, name, "set_name_slot_1048_de36");
}

/// Stores `number` in a number slot, widened with its sign.
///
/// Panics, naming `routine`, when the slot is not one of the six: the original would write
/// over whatever lies beside the slots, and no routine has been shown to do so.
fn store_number(slots: &mut MessageSlots, slot: i16, number: i16, routine: &str) {
    assert!(
        (0..NUMBER_SLOT_COUNT as i16).contains(&slot),
        "{routine} writes number slot {slot} of {NUMBER_SLOT_COUNT}"
    );
    slots.numbers[slot as usize] = i32::from(number);
}

/// The original's `set_text_arg_i_1010_ebb0`: stores a number for the next message, as
/// segment 1010 has it.
pub fn set_text_arg_i_1010_ebb0(slots: &mut MessageSlots, slot: i16, number: i16) {
    store_number(slots, slot, number, "set_text_arg_i_1010_ebb0");
}

/// The original's `set_text_arg_i_1020_a926`: stores a number for the next message, as
/// segment 1020 has it.
pub fn set_text_arg_i_1020_a926(slots: &mut MessageSlots, slot: i16, number: i16) {
    store_number(slots, slot, number, "set_text_arg_i_1020_a926");
}

/// The original's `set_text_arg_i_1030_eb46`: stores a number for the next message, as
/// segment 1030 has it.
pub fn set_text_arg_i_1030_eb46(slots: &mut MessageSlots, slot: i16, number: i16) {
    store_number(slots, slot, number, "set_text_arg_i_1030_eb46");
}

/// The original's `set_text_arg_i_1038_86cc`: stores a number for the next message, as
/// segment 1038 has it.
pub fn set_text_arg_i_1038_86cc(slots: &mut MessageSlots, slot: i16, number: i16) {
    store_number(slots, slot, number, "set_text_arg_i_1038_86cc");
}

/// The original's `set_text_arg_i_1048_db6a`: stores a number for the next message, as
/// segment 1048 has it.
pub fn set_text_arg_i_1048_db6a(slots: &mut MessageSlots, slot: i16, number: i16) {
    store_number(slots, slot, number, "set_text_arg_i_1048_db6a");
}
