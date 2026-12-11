//! The game's own ways to the system's resources hand over what the original ones do.

use colonization_rules::colony_name::get_colony_name;
use colonization_rules::far_pointer::FarPointer;
use colonization_rules::game::Game;
use colonization_rules::heap::Heap;
use colonization_rules::host::Resources;
use colonization_rules::message_arguments::MessageArguments;
use colonization_rules::nation::{
    NationText, NationTextTable, EUROPEAN_NATION_COUNT, NATION_TEXT_RECORD_BYTES,
};
use colonization_rules::popup_labels::{load_popup_labels, DEFAULT_POPUP_LABELS};
use colonization_rules::string_lists::{load_string, load_string_resource, LOADED_STRING_BYTES};
use colonization_rules::system_object_copies::*;
use colonization_rules::system_objects::{
    resource_file_ctor_1008_cf5a, resource_file_dtor_1008_cfa3, ResourceFile,
};
use colonization_rules::system_resources::*;
use colonization_rules::text::{text_at, TextPlace, TextPool};
use colonization_rules::text_copies::copy_text_resource;
use colonization_rules::text_reader::{
    great, meek, text_get, text_item_get, text_open, text_search, TextReader, LOADED_TEXT_BYTES,
    READER_BUFFER_BYTES,
};
use original_check::assert_matches_original;
use original_check::pattern_byte;

/// Matches `oracle/groups/system_resources.c`.
const NAME_BYTES: usize = 12;

#[derive(Clone, Copy)]
enum ResourceCall {
    Get = 1,
    Find,
    Lock,
    Unlock,
    Release,
    OpenFile = 8,
    CloseFile,
}

/// Notes the one call made on it, as the oracle's stand-ins do, and answers what it was
/// given to answer. Finding a resource by name writes a low line over each space of the
/// name, as the oracle's stand-in does.
#[derive(Default)]
struct NotingResources {
    answer: u32,
    call: u8,
    kind: [u8; 4],
    number: i16,
    resource: u32,
    name: [u8; NAME_BYTES],
    calls_made: u8,
}

impl NotingResources {
    fn note(&mut self, call: ResourceCall) {
        self.call = call as u8;
        self.calls_made += 1;
    }

    fn noted_bytes(&self) -> Vec<u8> {
        let mut bytes = vec![self.call];
        bytes.extend(self.kind);
        bytes.extend(self.number.to_le_bytes());
        bytes.extend(self.resource.to_le_bytes());
        bytes.extend(self.name);
        bytes.push(self.calls_made);
        bytes
    }
}

impl Resources for NotingResources {
    fn resource(&mut self, kind: &ResourceKind, number: i16) -> ResourceRef {
        self.note(ResourceCall::Get);
        self.kind = kind.0;
        self.number = number;
        ResourceRef(self.answer)
    }

    fn named_resource(&mut self, kind: &ResourceKind, name: &mut [u8]) -> ResourceRef {
        self.note(ResourceCall::Find);
        self.kind = kind.0;
        self.name.copy_from_slice(name);
        for letter in name.iter_mut().filter(|letter| **letter == b' ') {
            *letter = b'_';
        }
        ResourceRef(self.answer)
    }

    fn lock_resource(&mut self, resource: ResourceRef) -> FarPointer {
        self.note(ResourceCall::Lock);
        self.resource = resource.0;
        FarPointer(self.answer)
    }

    fn unlock_resource(&mut self, resource: ResourceRef) {
        self.note(ResourceCall::Unlock);
        self.resource = resource.0;
    }

    fn release_resource(&mut self, resource: ResourceRef) {
        self.note(ResourceCall::Release);
        self.resource = resource.0;
    }

    fn resource_size(&mut self, _resource: ResourceRef) -> u32 {
        panic!("none of these routines asks for a resource's size")
    }

    fn copy_resource_bytes(&mut self, _place: FarPointer, _into: &mut [u8]) {
        panic!("none of these routines copies a resource's bytes")
    }

    /// Matches the oracle's stand-in: the name's bytes are noted.
    fn open_resource_file(&mut self, name: &[u8]) -> i16 {
        self.note(ResourceCall::OpenFile);
        self.name.copy_from_slice(name);
        self.answer as i16
    }

    /// Matches the oracle's stand-in: the handle is noted as 16 bits.
    fn close_resource_file(&mut self, file: i16) {
        self.note(ResourceCall::CloseFile);
        self.resource = u32::from(file as u16);
    }
}

/// What a routine is given: the case hands every routine all of it.
struct Given {
    kind: ResourceKind,
    number: i16,
    name: [u8; NAME_BYTES],
    resource: ResourceRef,
}

/// Matches the oracle's runner: what a file of resources holds before it is opened.
const FILE_HANDLE_BEFORE: i16 = 0x5a5a;

/// Runs a routine and gives its answer, nought where it gives nothing. A file of resources
/// gives its handle afterwards; one let go of has the case's resource for its handle.
type ResourceRoutine = fn(&mut NotingResources, &mut Given) -> u32;

const ROUTINES: [(&str, ResourceRoutine); 20] = [
    ("ResourceFile_ctor_1008_cf5a", |resources, given| {
        let mut file = ResourceFile {
            handle: FILE_HANDLE_BEFORE,
        };
        resource_file_ctor_1008_cf5a(resources, &mut file, &given.name);
        u32::from(file.handle as u16)
    }),
    ("ResourceFile_dtor_1008_cfa3", |resources, given| {
        let file = ResourceFile {
            handle: given.resource.0 as i16,
        };
        resource_file_dtor_1008_cfa3(resources, &file);
        u32::from(file.handle as u16)
    }),
    ("ResourceFile_ctor_1010_281e", |resources, given| {
        let mut file = ResourceFile {
            handle: FILE_HANDLE_BEFORE,
        };
        resource_file_ctor_1010_281e(resources, &mut file, &given.name);
        u32::from(file.handle as u16)
    }),
    ("ResourceFile_ctor_1060_8409", |resources, given| {
        let mut file = ResourceFile {
            handle: FILE_HANDLE_BEFORE,
        };
        resource_file_ctor_1060_8409(resources, &mut file, &given.name);
        u32::from(file.handle as u16)
    }),
    ("ResourceFile_dtor_1010_2867", |resources, given| {
        let file = ResourceFile {
            handle: given.resource.0 as i16,
        };
        resource_file_dtor_1010_2867(resources, &file);
        u32::from(file.handle as u16)
    }),
    ("ResourceFile_dtor_1060_8452", |resources, given| {
        let file = ResourceFile {
            handle: given.resource.0 as i16,
        };
        resource_file_dtor_1060_8452(resources, &file);
        u32::from(file.handle as u16)
    }),
    ("MSGetResource_1010_2d16", |resources, given| {
        msget_resource_1010_2d16(resources, &given.kind, given.number).0
    }),
    ("MSGetResource_1060_8884", |resources, given| {
        msget_resource_1060_8884(resources, &given.kind, given.number).0
    }),
    ("resource_find_1040_a976", |resources, given| {
        resource_find_1040_a976(resources, &given.kind, &mut given.name).0
    }),
    ("resource_find_1050_8d9c", |resources, given| {
        resource_find_1050_8d9c(resources, &given.kind, &mut given.name).0
    }),
    ("MSLockResource_1010_2d39", |resources, given| {
        mslock_resource_1010_2d39(resources, given.resource).0
    }),
    ("MSLockResource_1040_a99c", |resources, given| {
        mslock_resource_1040_a99c(resources, given.resource).0
    }),
    ("MSLockResource_1050_8dc2", |resources, given| {
        mslock_resource_1050_8dc2(resources, given.resource).0
    }),
    ("MSLockResource_1060_88a7", |resources, given| {
        mslock_resource_1060_88a7(resources, given.resource).0
    }),
    ("MSUnlockResource_1010_2d72", |resources, given| {
        msunlock_resource_1010_2d72(resources, given.resource);
        0
    }),
    ("MSUnlockResource_1040_a9bc", |resources, given| {
        msunlock_resource_1040_a9bc(resources, given.resource);
        0
    }),
    ("MSUnlockResource_1050_8e02", |resources, given| {
        msunlock_resource_1050_8e02(resources, given.resource);
        0
    }),
    ("MSReleaseResource_1010_2d8e", |resources, given| {
        msrelease_resource_1010_2d8e(resources, given.resource);
        0
    }),
    ("MSReleaseResource_1040_a9d8", |resources, given| {
        msrelease_resource_1040_a9d8(resources, given.resource);
        0
    }),
    ("MSReleaseResource_1050_8e1e", |resources, given| {
        msrelease_resource_1050_8e1e(resources, given.resource);
        0
    }),
];

/// Two kinds, three numbers, names with and without spaces, and resources and answers of
/// the system that are none, small and of all four bytes: every routine is handed each,
/// so that one reading what is not its own shows.
#[test]
fn each_way_to_the_resources_matches_the_original() {
    const KINDS: [[u8; 4]; 2] = [*b"TEXT", *b"PCX\0"];
    const NUMBERS: [i16; 3] = [0, 133, -2];
    const NAMES: [[u8; NAME_BYTES]; 2] = [*b"NO.SPACES\0\0\0", *b"A NAME OF 3\0"];
    const REFS: [u32; 3] = [0, 0x21, 0xfedc_ba98];

    for (routine, ported_routine) in ROUTINES {
        let mut oracle_input = Vec::new();
        let mut ported_results = Vec::new();
        for kind in KINDS {
            for number in NUMBERS {
                for name in NAMES {
                    for resource in REFS {
                        for answer in REFS {
                            oracle_input.extend(kind);
                            oracle_input.extend(number.to_le_bytes());
                            oracle_input.extend(name);
                            oracle_input.extend(resource.to_le_bytes());
                            oracle_input.extend(answer.to_le_bytes());

                            let mut resources = NotingResources {
                                answer,
                                ..NotingResources::default()
                            };
                            let mut given = Given {
                                kind: ResourceKind(kind),
                                number,
                                name,
                                resource: ResourceRef(resource),
                            };
                            let given_back = ported_routine(&mut resources, &mut given);
                            ported_results.extend(given_back.to_le_bytes());
                            ported_results.extend(given.name);
                            ported_results.extend(resources.noted_bytes());
                        }
                    }
                }
            }
        }
        assert_matches_original(routine, &oracle_input, &ported_results);
    }
}

const MOST_LOGGED_CALLS: usize = 8;
const LOGGED_NAME_BYTES: usize = 32;
const RESOURCE_TEXT_BYTES: usize = 64;
const SIZE_CALL: u8 = 6;
const COPY_CALL: u8 = 7;

/// The system's resources with one text among them: every call is noted in order with the
/// resource or the place it was given, as the oracle's stand-ins note them.
struct LoggingResources {
    found: u32,
    held_at: u32,
    size: u32,
    text: [u8; RESOURCE_TEXT_BYTES],
    calls: Vec<(u8, u32)>,
    name: Vec<u8>,
    kind: [u8; 4],
    bytes_copied: u32,
}

impl LoggingResources {
    fn log_bytes(&self) -> Vec<u8> {
        assert!(
            self.calls.len() <= MOST_LOGGED_CALLS,
            "more calls than are compared"
        );
        let mut calls = [0u8; MOST_LOGGED_CALLS];
        let mut given = [0u32; MOST_LOGGED_CALLS];
        for (place, (call, resource)) in self.calls.iter().enumerate() {
            calls[place] = *call;
            given[place] = *resource;
        }
        let mut name = self.name.clone();
        name.resize(LOGGED_NAME_BYTES, 0);
        let mut bytes = vec![self.calls.len() as u8];
        bytes.extend(calls);
        bytes.extend(given.into_iter().flat_map(u32::to_le_bytes));
        bytes.extend(name);
        bytes.extend(self.kind);
        bytes.extend(self.bytes_copied.to_le_bytes());
        bytes
    }
}

impl Resources for LoggingResources {
    fn resource(&mut self, _kind: &ResourceKind, _number: i16) -> ResourceRef {
        panic!("text_open finds its text by name")
    }

    fn named_resource(&mut self, kind: &ResourceKind, name: &mut [u8]) -> ResourceRef {
        self.calls.push((ResourceCall::Find as u8, 0));
        self.kind = kind.0;
        self.name = name
            .iter()
            .copied()
            .take_while(|letter| *letter != 0)
            .collect();
        ResourceRef(self.found)
    }

    fn lock_resource(&mut self, resource: ResourceRef) -> FarPointer {
        self.calls.push((ResourceCall::Lock as u8, resource.0));
        FarPointer(self.held_at)
    }

    fn unlock_resource(&mut self, resource: ResourceRef) {
        self.calls.push((ResourceCall::Unlock as u8, resource.0));
    }

    fn release_resource(&mut self, resource: ResourceRef) {
        self.calls.push((ResourceCall::Release as u8, resource.0));
    }

    fn resource_size(&mut self, resource: ResourceRef) -> u32 {
        self.calls.push((SIZE_CALL, resource.0));
        self.size
    }

    fn copy_resource_bytes(&mut self, place: FarPointer, into: &mut [u8]) {
        self.calls.push((COPY_CALL, place.0));
        self.bytes_copied = into.len() as u32;
        into.copy_from_slice(&self.text[..into.len()]);
    }

    fn open_resource_file(&mut self, _name: &[u8]) -> i16 {
        panic!("no routine checked here opens a file of resources")
    }

    fn close_resource_file(&mut self, _file: i16) {
        panic!("no routine checked here closes a file of resources")
    }
}

fn extend_with_field_cursor(bytes: &mut Vec<u8>, reader: &TextReader) {
    bytes.extend(i16::from(reader.reads_fields_from_loaded_text).to_le_bytes());
    bytes.extend((reader.line_cursor as i16).to_le_bytes());
}

/// No name, and names of one letter, of several, with a space, and of the 31 letters that
/// fit; a resource that is not found, and found ones that the system cannot hold in place
/// and can; texts of no bytes, of one, of a few lines of fields, of a line longer than the
/// line buffer, and of all the bytes the resource has, each ending before, at and after a
/// line's end, so that what the text loaded before held shows after it; none, one and two
/// fields read before the first line.
///
/// Left out: names of 32 letters and more, and texts of 4,096 bytes and more, which the
/// port refuses; the oracle's resource holds 64 bytes.
#[test]
fn text_open_matches_the_original() {
    const LOADED_TEXT_SHOWN: usize = 96;
    const NAMES: [Option<&[u8]>; 5] = [
        None,
        Some(b"A"),
        Some(b"SCORE"),
        Some(b"TWO WORDS"),
        Some(b"ABCDEFGHIJKLMNOPQRSTUVWXYZ01234"),
    ];
    const FOUND: [(u32, u32); 4] = [
        (0, 0x5555),
        (0x21, 0),
        (0x21, 0x0bad_0000),
        (0xfedc_ba98, 7),
    ];
    const TEXTS: [&[u8]; 5] = [
        b"one, two ,three\nfour_five,six\n\nlast",
        b",,x\n",
        b"no line ends here and the letters run on past the line buffer..!",
        b"\n\n",
        b"a\0b,c\nd",
    ];
    const SIZES: [u32; 7] = [0, 1, 4, 15, 16, 30, 64];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for name in NAMES {
        for (found, held_at) in FOUND {
            for text in TEXTS {
                for size in SIZES {
                    for fields_first in 0..3u8 {
                        let mut resource_text = [b'#'; RESOURCE_TEXT_BYTES];
                        resource_text[..text.len()].copy_from_slice(text);
                        let mut name_bytes = name.unwrap_or(b"").to_vec();
                        name_bytes.resize(LOGGED_NAME_BYTES, 0);
                        oracle_input.push(u8::from(name.is_some()));
                        oracle_input.extend(name_bytes);
                        oracle_input.extend(found.to_le_bytes());
                        oracle_input.extend(held_at.to_le_bytes());
                        oracle_input.extend(size.to_le_bytes());
                        oracle_input.extend(resource_text);
                        oracle_input.push(fields_first);

                        let mut resources = LoggingResources {
                            found,
                            held_at,
                            size,
                            text: resource_text,
                            calls: Vec::new(),
                            name: Vec::new(),
                            kind: [0; 4],
                            bytes_copied: 0,
                        };
                        let mut reader = TextReader::empty();
                        reader.loaded_text = (0..LOADED_TEXT_BYTES)
                            .map(|place| {
                                if place < LOADED_TEXT_SHOWN - 1 {
                                    b'a' + (place % 26) as u8
                                } else {
                                    0
                                }
                            })
                            .collect();
                        reader.line[..5].copy_from_slice(b"ab,cd");
                        reader.read_position = 3;
                        reader.line_cursor = 2;

                        let answer = text_open(&mut reader, &mut resources, name);
                        ported_results.extend(answer.to_le_bytes());
                        ported_results.extend(resources.log_bytes());
                        ported_results.extend(&reader.loaded_text[..LOADED_TEXT_SHOWN]);
                        ported_results.extend((reader.read_position as i16).to_le_bytes());
                        extend_with_field_cursor(&mut ported_results, &reader);
                        for field in 0..2 {
                            if field < fields_first {
                                text_item_get(&mut reader);
                            }
                            ported_results.extend(reader.field);
                        }
                        text_get(&mut reader);
                        ported_results.extend(reader.line);
                        ported_results.extend((reader.read_position as i16).to_le_bytes());
                        extend_with_field_cursor(&mut ported_results, &reader);
                        text_item_get(&mut reader);
                        ported_results.extend(reader.field);
                    }
                }
            }
        }
    }
    assert_matches_original("text_open", &oracle_input, &ported_results);
}

const GREAT_NAME_BYTES: usize = 24;
const NAME_SLOTS_PATTERN_SALT: usize = 91;

/// What a case of the routines that read up to a line of a named text gives.
#[derive(Clone, Copy)]
struct LinesCase {
    name: Option<&'static [u8]>,
    slot: i16,
    line: i16,
    size: u32,
    text: &'static [u8],
}

impl LinesCase {
    fn resource_text(&self) -> [u8; RESOURCE_TEXT_BYTES] {
        let mut resource_text = [b'#'; RESOURCE_TEXT_BYTES];
        resource_text[..self.text.len()].copy_from_slice(self.text);
        resource_text
    }

    fn bytes(&self) -> Vec<u8> {
        let mut name = self.name.unwrap_or(b"").to_vec();
        name.resize(GREAT_NAME_BYTES, 0);
        let mut bytes = vec![u8::from(self.name.is_some())];
        bytes.extend(name);
        bytes.extend(self.slot.to_le_bytes());
        bytes.extend(self.line.to_le_bytes());
        bytes.extend(self.size.to_le_bytes());
        bytes.extend(self.resource_text());
        bytes
    }

    fn resources(&self) -> LoggingResources {
        LoggingResources {
            found: 0x21,
            held_at: 0x4000,
            size: self.size,
            text: self.resource_text(),
            calls: Vec::new(),
            name: Vec::new(),
            kind: [0; 4],
            bytes_copied: 0,
        }
    }
}

fn reader_before_a_case() -> TextReader {
    const LOADED_TEXT_SHOWN: usize = 96;

    let mut reader = TextReader::empty();
    reader.loaded_text = (0..LOADED_TEXT_BYTES)
        .map(|place| {
            if place < LOADED_TEXT_SHOWN - 1 {
                b'a' + (place % 26) as u8
            } else {
                0
            }
        })
        .collect();
    reader.line[..5].copy_from_slice(b"ab,cd");
    reader.read_position = 3;
    reader.line_cursor = 2;
    reader
}

fn patterned_arguments() -> MessageArguments {
    let mut arguments = MessageArguments::BLANK;
    for (position, byte) in arguments.names.iter_mut().enumerate() {
        *byte = pattern_byte(position, NAME_SLOTS_PATTERN_SALT);
    }
    arguments
}

fn extend_with_lines_answer(
    bytes: &mut Vec<u8>,
    resources: &LoggingResources,
    reader: &TextReader,
    arguments: &MessageArguments,
) {
    bytes.extend(resources.log_bytes());
    bytes.extend(reader.line);
    bytes.extend((reader.read_position as i16).to_le_bytes());
    extend_with_field_cursor(bytes, reader);
    bytes.extend(arguments.names);
}

const LINES_TEXT: &[u8] = b"first line\nsecond,with_fields\n\n  fourth  \nfifth";

/// A text of five lines read up to each of them, to none (a line below nought) and to the
/// line after the last, which is read from what the text loaded before left; a text of no
/// bytes; no name, for which the lines are read from the text loaded before.
///
/// Left out: lines so far on that reading them leaves the loaded text, which the port
/// refuses; the original then reads what follows the text in memory.
#[test]
fn text_search_matches_the_original() {
    let mut cases = Vec::new();
    for name in [Some(&b"SCORE"[..]), Some(b"A"), None] {
        for line in -2..=5 {
            for (size, text) in [(LINES_TEXT.len() as u32, LINES_TEXT), (0, b"")] {
                cases.push(LinesCase {
                    name,
                    slot: 0,
                    line,
                    size,
                    text,
                });
            }
        }
    }

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in cases {
        oracle_input.extend(case.bytes());
        let mut resources = case.resources();
        let mut reader = reader_before_a_case();
        let arguments = patterned_arguments();
        let answer = text_search(&mut reader, &mut resources, case.name, case.line);
        ported_results.extend(answer.to_le_bytes());
        extend_with_lines_answer(&mut ported_results, &resources, &reader, &arguments);
    }
    assert_matches_original("text_search", &oracle_input, &ported_results);
}

/// Each name slot, with names of no letters, of one and of several; a text of five lines
/// read up to each of them, to none (a line below nought), for which the slot is given
/// the name the text was looked up under, and to the line after the last; a text of no
/// bytes.
///
/// Left out: names that with `GREAT` before them pass the 31 letters a text is looked up
/// under, slots past the last, and lines so far on that reading them leaves the loaded
/// text, all of which the port refuses.
#[test]
fn great_matches_the_original() {
    let mut cases = Vec::new();
    for name in [&b""[..], b"X", b"FOUNDERS"] {
        for slot in 0..7 {
            for line in -1..=5 {
                for (size, text) in [(LINES_TEXT.len() as u32, LINES_TEXT), (0, b"")] {
                    cases.push(LinesCase {
                        name: Some(name),
                        slot,
                        line,
                        size,
                        text,
                    });
                }
            }
        }
    }

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in cases {
        oracle_input.extend(case.bytes());
        let mut resources = case.resources();
        let mut reader = reader_before_a_case();
        let mut arguments = patterned_arguments();
        great(
            &mut reader,
            &mut arguments,
            &mut resources,
            case.slot,
            case.name.expect("every case of great has a name"),
            case.line,
        );
        extend_with_lines_answer(&mut ported_results, &resources, &reader, &arguments);
    }
    assert_matches_original("great", &oracle_input, &ported_results);
}

/// Each name slot, asked for the first line and for the second, by 1 and by other numbers
/// that are not nought; a text of five lines, of one line and of no bytes, for which the
/// lines are read from what the text loaded before left.
///
/// Left out: slots past the last, which the port refuses.
#[test]
fn meek_matches_the_original() {
    const ONE_LINE: &[u8] = b"only";

    let mut cases = Vec::new();
    for slot in 0..7 {
        for first_line_asked in [0i16, 1, 2, -1, 0x100] {
            for (size, text) in [
                (LINES_TEXT.len() as u32, LINES_TEXT),
                (ONE_LINE.len() as u32, ONE_LINE),
                (0, b""),
            ] {
                cases.push(LinesCase {
                    name: None,
                    slot,
                    line: first_line_asked,
                    size,
                    text,
                });
            }
        }
    }

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in cases {
        oracle_input.extend(case.bytes());
        let mut resources = case.resources();
        let mut reader = reader_before_a_case();
        let mut arguments = patterned_arguments();
        meek(
            &mut reader,
            &mut arguments,
            &mut resources,
            case.slot,
            case.line != 0,
        );
        extend_with_lines_answer(&mut ported_results, &resources, &reader, &arguments);
    }
    assert_matches_original("meek", &oracle_input, &ported_results);
}

const COLONY_NAMES: &[u8] = b"Jamestown\n Fort_R , x\nEnd@\nA_Name_Longer_Than_23_Letters\n\n@x\n";
const COLONY_NAMES_WITHOUT_AN_END: &[u8] = b"Quebec\nMontreal";
const NAME_PATTERN_SALT: usize = 29;
const NATION_TEXTS_PATTERN_SALT: usize = 17;

fn patterned_nation_texts() -> NationTextTable {
    let mut nation_texts = [NationText::BLANK; EUROPEAN_NATION_COUNT as usize];
    for (nation, nation_text) in nation_texts.iter_mut().enumerate() {
        for (position, byte) in nation_text.0.iter_mut().enumerate() {
            *byte = pattern_byte(
                nation * NATION_TEXT_RECORD_BYTES + position,
                NATION_TEXTS_PATTERN_SALT,
            );
        }
    }
    nation_texts
}

/// Each European power with every count of names used from below nought to past the end
/// of a list: the first name, names with blanks, fields and underscores, a name longer
/// than 23 letters, a name that ends with the sign that ends the list, an empty line,
/// and the line that starts with that sign, at which the first name is given whole and
/// nothing is counted; a list of no bytes; and a list without an
/// end read up to its last line.
///
/// Left out: counts so high that reading the lines leaves the loaded text, which the
/// port refuses, and counts within one of the greatest 16 bits hold, whose line number
/// wraps in the original and not in the oracle's wider `int`.
#[test]
fn get_colony_name_matches_the_original() {
    let mut cases = Vec::new();
    for nation in 0..i16::from(EUROPEAN_NATION_COUNT) {
        for names_used in -2..=7 {
            for (size, text) in [(COLONY_NAMES.len() as u32, COLONY_NAMES), (0, b"")] {
                cases.push(LinesCase {
                    name: None,
                    slot: nation,
                    line: names_used,
                    size,
                    text,
                });
            }
        }
        for names_used in -1..=1 {
            cases.push(LinesCase {
                name: None,
                slot: nation,
                line: names_used,
                size: COLONY_NAMES_WITHOUT_AN_END.len() as u32,
                text: COLONY_NAMES_WITHOUT_AN_END,
            });
        }
    }

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in cases {
        oracle_input.extend(case.bytes());
        let mut resources = case.resources();
        let mut reader = reader_before_a_case();
        let arguments = patterned_arguments();
        let mut nation_texts = patterned_nation_texts();
        nation_texts[case.slot as usize].set_colony_names_used(case.line);
        let mut name = [0; READER_BUFFER_BYTES];
        for (position, byte) in name.iter_mut().enumerate() {
            *byte = pattern_byte(position, NAME_PATTERN_SALT);
        }
        get_colony_name(
            &mut reader,
            &mut resources,
            &mut nation_texts,
            case.slot,
            &mut name,
        );
        ported_results.extend(name);
        extend_with_lines_answer(&mut ported_results, &resources, &reader, &arguments);
        ported_results.extend(reader.field);
        for nation_text in nation_texts {
            ported_results.extend(nation_text.0);
        }
    }
    assert_matches_original("get_colony_name", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "get_colony_name would read the colony names of nation 4")]
fn get_colony_name_refuses_a_nation_without_names() {
    let case = LinesCase {
        name: None,
        slot: 4,
        line: 0,
        size: 0,
        text: b"",
    };
    get_colony_name(
        &mut reader_before_a_case(),
        &mut case.resources(),
        &mut patterned_nation_texts(),
        case.slot,
        &mut [0; READER_BUFFER_BYTES],
    );
}

const POOL_BLOCK_BYTES: usize = 128;
const POPUP_LABEL_SHOWN: usize = 16;
const LABEL_BEYOND_COUNT: i16 = -1;

/// A pool not locked yet, `used` bytes of its block handed out and `count` texts stored,
/// its block three letters and a zero byte over and over.
fn pool_of_short_texts(used: i16, count: i16) -> TextPool {
    let block = (0..POOL_BLOCK_BYTES)
        .map(|position| if position % 4 == 3 { 0 } else { b'p' })
        .collect();
    let mut pool = TextPool::empty();
    pool.heap = Heap::locked_over(block);
    pool.heap.is_locked = false;
    pool.heap.used = used as u16;
    pool.heap.avail = POOL_BLOCK_BYTES as u16 - used as u16;
    pool.count = count;
    pool
}

/// Matches `oracle/groups/system_resources.c`: where a label points, and its first bytes.
fn label_answer(pool: &TextPool, label: TextPlace) -> Vec<u8> {
    let place = match label {
        TextPlace::Stored(start) => start as i16,
        TextPlace::BeyondCount => LABEL_BEYOND_COUNT,
        TextPlace::Fixed(_) => {
            let program_label = DEFAULT_POPUP_LABELS
                .iter()
                .position(|default| *default == label)
                .expect("a fixed label is one of the program file's");
            -2 - program_label as i16
        }
    };
    let text = text_at(pool, label, "the check");
    let mut shown = [0; POPUP_LABEL_SHOWN];
    let letters = text.len().min(POPUP_LABEL_SHOWN - 1);
    shown[..letters].copy_from_slice(&text[..letters]);
    let mut bytes = place.to_le_bytes().to_vec();
    bytes.extend(shown);
    bytes
}

/// Texts of three lines and more, of fewer lines, of no bytes, and with a label longer than
/// is compared; read into an empty pool and one with bytes handed out and texts stored.
///
/// Left out: lines long enough to fill the pool's block, which the port refuses.
#[test]
fn load_popup_labels_matches_the_original() {
    const TEXTS: [&[u8]; 4] = [
        b"Fine\nAide\nAnnuler\nextra",
        b"Only one\n",
        b"",
        b"A label longer than shown\nB\nC",
    ];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for text in TEXTS {
        for used in [0, 8] {
            for count in [0, 2] {
                let case = LinesCase {
                    name: None,
                    slot: used,
                    line: count,
                    size: text.len() as u32,
                    text,
                };
                oracle_input.extend(case.bytes());
                let mut resources = case.resources();
                let mut game = Game::blank();
                game.text_reader = reader_before_a_case();
                game.text_pool = pool_of_short_texts(used, count);
                load_popup_labels(&mut game, &mut resources);
                extend_with_lines_answer(
                    &mut ported_results,
                    &resources,
                    &game.text_reader,
                    &patterned_arguments(),
                );
                for number in game.popup_label_numbers {
                    ported_results.extend(number.to_le_bytes());
                }
                for label in game.popup_labels {
                    ported_results.extend(label_answer(&game.text_pool, label));
                }
                ported_results.extend(game.text_pool.count.to_le_bytes());
                ported_results.extend(game.text_pool.heap.used.to_le_bytes());
                ported_results.extend(game.text_pool.heap.memory.as_ref().expect("a block"));
            }
        }
    }
    assert_matches_original("load_popup_labels", &oracle_input, &ported_results);
}

#[test]
fn the_popup_labels_before_loading_are_the_originals() {
    let game = Game::blank();
    let mut ported_results = Vec::new();
    for label in game.popup_labels {
        let text = text_at(&game.text_pool, label, "the check");
        let mut shown = [0; POPUP_LABEL_SHOWN];
        shown[..text.len()].copy_from_slice(text);
        ported_results.extend(shown);
    }
    assert_matches_original("popup_labels_before_loading", &[0], &ported_results);
}

/// Matches `load_string_resource`'s runner in `oracle/groups/system_resources.c`.
const STRING_LIST_BYTES: usize = 64;
const UNTOUCHED_STRING_BYTE: u8 = 0x5a;
const LIST_HELD_AT: FarPointer = FarPointer(0x4000);

/// A resource among the system's, found under the answer, which holding in place gives
/// the bytes of. Its calls are noted and logged as the oracle's stand-ins note and log
/// them; reading its bytes is neither, as the original reads them where they are held.
struct HeldResources {
    noted: NotingResources,
    logged: LoggingResources,
    held: Vec<u8>,
}

impl HeldResources {
    fn holding(held: &[u8], found: u32) -> HeldResources {
        HeldResources {
            noted: NotingResources {
                answer: found,
                ..NotingResources::default()
            },
            logged: LoggingResources {
                found,
                held_at: LIST_HELD_AT.0,
                size: held.len() as u32,
                text: [0; RESOURCE_TEXT_BYTES],
                calls: Vec::new(),
                name: Vec::new(),
                kind: [0; 4],
                bytes_copied: 0,
            },
            held: held.to_vec(),
        }
    }

    fn note_and_log(&mut self, call: ResourceCall, resource: ResourceRef) {
        self.noted.note(call);
        self.noted.resource = resource.0;
        self.logged.calls.push((call as u8, resource.0));
    }
}

impl Resources for HeldResources {
    fn resource(&mut self, kind: &ResourceKind, number: i16) -> ResourceRef {
        self.noted.resource(kind, number)
    }

    /// Matches the oracle's stand-in: logged with the kind and the name as far as its zero
    /// byte, and noted with the kind and the name's first bytes.
    fn named_resource(&mut self, kind: &ResourceKind, name: &mut [u8]) -> ResourceRef {
        self.logged.named_resource(kind, name);
        self.noted.named_resource(kind, &mut name[..NAME_BYTES])
    }

    fn lock_resource(&mut self, resource: ResourceRef) -> FarPointer {
        self.note_and_log(ResourceCall::Lock, resource);
        LIST_HELD_AT
    }

    fn unlock_resource(&mut self, resource: ResourceRef) {
        self.note_and_log(ResourceCall::Unlock, resource);
    }

    fn release_resource(&mut self, resource: ResourceRef) {
        self.note_and_log(ResourceCall::Release, resource);
    }

    fn resource_size(&mut self, _resource: ResourceRef) -> u32 {
        self.held.len() as u32
    }

    fn copy_resource_bytes(&mut self, place: FarPointer, into: &mut [u8]) {
        assert_eq!(
            place, LIST_HELD_AT,
            "the bytes are read where they are held"
        );
        into.copy_from_slice(&self.held[..into.len()]);
    }

    fn open_resource_file(&mut self, _name: &[u8]) -> i16 {
        unreachable!("no routine checked here opens a file of resources")
    }

    fn close_resource_file(&mut self, _file: i16) {
        unreachable!("no routine checked here closes a file of resources")
    }
}

/// A list's bytes: its count, high byte first, then each string's length and letters,
/// then '#' to the end.
fn string_list(count: u16, strings: &[&[u8]]) -> [u8; STRING_LIST_BYTES] {
    let mut bytes = count.to_be_bytes().to_vec();
    for string in strings {
        bytes.push(string.len() as u8);
        bytes.extend_from_slice(string);
    }
    bytes.resize(STRING_LIST_BYTES, b'#');
    bytes.try_into().expect("the strings fit the list")
}

/// Lists of three strings, one of them empty; of one string that fills the list; of more
/// strings than a byte counts; of none. Each with the numbers of the strings asked for:
/// every one there is, the one past the last, far past it and below nought.
fn string_lists() -> [([u8; STRING_LIST_BYTES], &'static [i16]); 4] {
    let longest: &[u8] = &[b'L'; STRING_LIST_BYTES - 3];
    [
        (
            string_list(3, &[b"ab", b"", b"xyz"]),
            &[1, 2, 3, 4, 100, -1, i16::MIN],
        ),
        (string_list(1, &[longest]), &[1, 2, -2]),
        (
            string_list(0x0102, &[b"first", b"second"]),
            &[1, 2, 259, 300],
        ),
        (string_list(0, &[]), &[1, 2, -1]),
    ]
}

/// Each list of [`string_lists`] under each of the strings asked of it, as `load_string`
/// numbers them when `counted_from` is nought; found, and not found, under list numbers
/// below nought, nought and above.
///
/// Left out: string nought, which the original takes as string 65,536 and reads far past
/// any list for, and which the port refuses; and counts of 32,768 and more, which the
/// original's 16-bit count takes as below nought and the oracle's 32-bit one does not; and
/// for `load_string` the string below the lowest 16 bits hold, whose number it adds one to.
fn assert_strings_load_as_the_original(
    routine: &str,
    counted_from: i16,
    load: fn(&mut HeldResources, &mut [u8; LOADED_STRING_BYTES], i16, i16),
) {
    const FOUND: [u32; 3] = [0, 0x21, 0xfedc_ba98];
    const LISTS: [i16; 3] = [0, 7, -1];
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (variant, (list_bytes, indexes)) in string_lists().into_iter().enumerate() {
        for index in indexes {
            for found in FOUND {
                let list = LISTS[variant % LISTS.len()];
                let Some(asked) = index.checked_sub(1 - counted_from) else {
                    continue;
                };
                oracle_input.extend(list.to_le_bytes());
                oracle_input.extend(asked.to_le_bytes());
                oracle_input.extend(found.to_le_bytes());
                oracle_input.extend(list_bytes);

                let mut resources = HeldResources::holding(&list_bytes, found);
                let mut string = [UNTOUCHED_STRING_BYTE; LOADED_STRING_BYTES];
                load(&mut resources, &mut string, list, asked);
                ported_results.extend(string);
                ported_results.extend(resources.logged.log_bytes());
                ported_results.extend(resources.noted.noted_bytes());
            }
        }
    }
    assert_matches_original(routine, &oracle_input, &ported_results);
}

#[test]
fn load_string_resource_matches_the_original() {
    assert_strings_load_as_the_original(
        "load_string_resource",
        1,
        |resources, string, list, index| {
            load_string_resource(resources, string, list, index);
        },
    );
}

#[test]
fn load_string_matches_the_original() {
    assert_strings_load_as_the_original("load_string", 0, |resources, string, list, index| {
        let mut game = Game::blank();
        game.loaded_string = *string;
        load_string(&mut game, resources, list, index);
        *string = game.loaded_string;
    });
}

/// Names of no letter, one, with a space, and the 31 that fit; texts found and not; counts
/// of nought, one, short of the text's zero byte, past it and of all the bytes; texts with
/// a zero byte at once, later, and none, copied only as far as their bytes go.
///
/// Left out: names of 32 letters and more, counts past 64 and below nought, which the
/// port refuses, as the original writes past the bytes it is given.
#[test]
fn copy_text_resource_matches_the_original() {
    const NAMES: [&[u8]; 4] = [b"", b"A", b"TWO WORDS", b"ABCDEFGHIJKLMNOPQRSTUVWXYZ01234"];
    const FOUND: [u32; 2] = [0, 0x21];
    const COUNTS: [i16; 5] = [0, 1, 4, 9, RESOURCE_TEXT_BYTES as i16];
    let texts: [Vec<u8>; 3] = [
        b"\0rest".to_vec(),
        b"hello\0world".to_vec(),
        vec![b'#'; RESOURCE_TEXT_BYTES],
    ];
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for name in NAMES {
        for found in FOUND {
            for count in COUNTS {
                for text in &texts {
                    let mut held = text.clone();
                    held.resize(RESOURCE_TEXT_BYTES, b'*');
                    let mut name_bytes = name.to_vec();
                    name_bytes.resize(LOGGED_NAME_BYTES, 0);
                    oracle_input.extend(name_bytes);
                    oracle_input.extend(found.to_le_bytes());
                    oracle_input.extend(count.to_le_bytes());
                    oracle_input.extend(&held);

                    let mut resources = HeldResources::holding(&held, found);
                    let mut into = [UNTOUCHED_STRING_BYTE; RESOURCE_TEXT_BYTES];
                    let copied = copy_text_resource(&mut resources, name, &mut into, count);
                    ported_results.extend(copied.to_le_bytes());
                    ported_results.extend(into);
                    ported_results.extend(resources.logged.log_bytes());
                    ported_results.extend(resources.noted.noted_bytes());
                }
            }
        }
    }
    assert_matches_original("copy_text_resource", &oracle_input, &ported_results);
}
