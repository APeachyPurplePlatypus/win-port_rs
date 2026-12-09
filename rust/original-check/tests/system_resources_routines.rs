//! The game's own ways to the system's resources hand over what the original ones do.

use colonization_rules::far_pointer::FarPointer;
use colonization_rules::host::Resources;
use colonization_rules::system_resources::*;
use colonization_rules::text_reader::{
    text_get, text_item_get, text_open, TextReader, LOADED_TEXT_BYTES,
};
use original_check::assert_matches_original;

/// Matches `oracle/groups/system_resources.c`.
const NAME_BYTES: usize = 12;

#[derive(Clone, Copy)]
enum ResourceCall {
    Get = 1,
    Find,
    Lock,
    Unlock,
    Release,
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
}

/// What a routine is given: the case hands every routine all of it.
struct Given {
    kind: ResourceKind,
    number: i16,
    name: [u8; NAME_BYTES],
    resource: ResourceRef,
}

/// Runs a routine and gives its answer, nought where it gives nothing.
type ResourceRoutine = fn(&mut NotingResources, &mut Given) -> u32;

const ROUTINES: [(&str, ResourceRoutine); 14] = [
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
