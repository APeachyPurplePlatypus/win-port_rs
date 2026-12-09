//! The game's own ways to the system's resources hand over what the original ones do.

use colonization_rules::far_pointer::FarPointer;
use colonization_rules::host::Resources;
use colonization_rules::system_resources::*;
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
