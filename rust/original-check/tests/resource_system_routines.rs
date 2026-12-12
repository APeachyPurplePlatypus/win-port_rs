//! Finding, loading and releasing the game's resources, and opening and closing libraries of
//! them, give the same results as the original's.
//!
//! The original asks the system; its oracle answers from stand-ins over a small fixed set of
//! modules (see `oracle/drawing_groups/resource_system.c`). Here the same modules are written
//! out as Windows 3.1 libraries and read back, so the check covers the reading of the files
//! as well as the routines' own search: the program first, then each open library in the
//! order it was opened.

use colonization_host::memory::{block_size, msallocate_handle, mshlock, Memory};
use colonization_host::resource_library::ResourceLibrary;
use colonization_host::resources::{
    close_resource_dll, msget_named_resource, msget_resource, mslock_resource, msopen_res_file,
    msrelease_resource, msunlock_resource, LibraryFiles, ResourceSystem,
};
use colonization_host::sprite_loading::{sprite_init, sprite_lock, sprite_unlock};
use colonization_rules::drawing::Sprite;
use colonization_rules::far_pointer::FarPointer;
use original_check::assert_drawing_matches_original;

const NAME_BYTES: usize = 12;
const STEPS: usize = 12;
const SHOWN_BYTES: usize = 8;
const NUMBERED: u16 = 0x8000;

/// What a resource is known by: a number, or a name.
#[derive(Clone, Copy)]
enum Known {
    Number(i16),
    Name(&'static str),
}

#[derive(Clone, Copy)]
struct StandIn<'a> {
    kind: &'static str,
    known: Known,
    contents: &'a [u8],
}

const fn numbered(kind: &'static str, number: i16, contents: &'static str) -> StandIn<'static> {
    StandIn {
        kind,
        known: Known::Number(number),
        contents: contents.as_bytes(),
    }
}

const fn named(kind: &'static str, name: &'static str, contents: &'static str) -> StandIn<'static> {
    StandIn {
        kind,
        known: Known::Name(name),
        contents: contents.as_bytes(),
    }
}

/// The program's resources, and the libraries', as the oracle's stand-ins have them.
const PROGRAM: &[StandIn<'static>] = &[
    numbered("SPRT", 1, "program sprite one"),
    named("TEXT", "ABANDON", "program text"),
    numbered("CVPC", 7, "program picture"),
];
const LIBRARIES: [(&str, &[StandIn<'static>]); 3] = [
    (
        "LIBA.DLL",
        &[
            numbered("SPRT", 1, "first library sprite one"),
            numbered("SPRT", 2, "first library sprite two"),
            named("TEXT", "NEW_WORLD", "first library new world"),
            named("TEXT", "KING_S_MEN", "the king's men"),
        ],
    ),
    (
        "LIBB.DLL",
        &[
            numbered("SPRT", 2, "second library two"),
            numbered("SPRT", 3, "second library three"),
            named("TEXT", "ABANDON", "second abandon"),
            numbered("SPRT", -2, "minus two"),
        ],
    ),
    (
        "LIBC.DLL",
        &[
            numbered("SPRT", 3, "third library three"),
            numbered("SPRT", 4, "third library four"),
            numbered("CVPC", 7, "third picture"),
        ],
    ),
];

/// Writes resources out as a Windows 3.1 library: the two headers, a resource table with
/// each kind and named resource by name, and the resources one after another, unaligned.
fn library_bytes(resources: &[StandIn]) -> Vec<u8> {
    const NEW_HEADER: usize = 0x40;
    const TABLE: usize = 0x80;
    let mut kinds: Vec<&str> = Vec::new();
    for resource in resources {
        if !kinds.contains(&resource.kind) {
            kinds.push(resource.kind);
        }
    }
    let entries_bytes = kinds.len() * 8 + resources.len() * 12;
    let names_start = 2 + entries_bytes + 2;
    let mut names: Vec<u8> = Vec::new();
    let mut name_offset = |name: &str| {
        let offset = (names_start + names.len()) as u16;
        names.push(name.len() as u8);
        names.extend(name.as_bytes());
        offset
    };
    let contents_bytes: usize = resources
        .iter()
        .map(|resource| resource.contents.len())
        .sum();
    let data_start = TABLE + names_start + 0x100;
    let mut table = 0u16.to_le_bytes().to_vec();
    let mut data: Vec<u8> = Vec::new();
    for kind in &kinds {
        let of_kind: Vec<&StandIn> = resources
            .iter()
            .filter(|resource| resource.kind == *kind)
            .collect();
        table.extend(name_offset(kind).to_le_bytes());
        table.extend((of_kind.len() as u16).to_le_bytes());
        table.extend([0; 4]);
        for resource in of_kind {
            let id = match resource.known {
                Known::Number(number) => NUMBERED | number as u16,
                Known::Name(name) => name_offset(name),
            };
            table.extend(((data_start + data.len()) as u16).to_le_bytes());
            table.extend((resource.contents.len() as u16).to_le_bytes());
            table.extend([0; 2]);
            table.extend(id.to_le_bytes());
            table.extend([0; 4]);
            data.extend(resource.contents);
        }
    }
    table.extend([0, 0]);
    table.extend(names);
    assert!(
        TABLE + table.len() <= data_start,
        "the test library's table overruns its data"
    );

    let mut bytes = vec![0; TABLE];
    bytes[..2].copy_from_slice(b"MZ");
    bytes[0x3c..0x40].copy_from_slice(&(NEW_HEADER as u32).to_le_bytes());
    bytes[NEW_HEADER..NEW_HEADER + 2].copy_from_slice(b"NE");
    bytes[NEW_HEADER + 0x24..NEW_HEADER + 0x26]
        .copy_from_slice(&((TABLE - NEW_HEADER) as u16).to_le_bytes());
    bytes.extend(table);
    bytes.resize(data_start, 0);
    bytes.extend(data);
    assert_eq!(bytes.len(), data_start + contents_bytes);
    bytes
}

fn read_library(name: &str, resources: &[StandIn]) -> ResourceLibrary {
    ResourceLibrary::read(name, library_bytes(resources)).unwrap_or_else(|error| panic!("{error}"))
}

/// The three libraries, found by name without regard to case.
struct StandInFiles;

impl LibraryFiles for StandInFiles {
    fn load(&mut self, name: &[u8]) -> Option<ResourceLibrary> {
        LIBRARIES
            .iter()
            .find(|(library, _)| library.as_bytes().eq_ignore_ascii_case(name))
            .map(|(library, resources)| read_library(library, resources))
    }
}

#[derive(Clone, Copy)]
enum Step {
    Open(&'static str),
    Close(i16),
    FindNumbered(&'static str, i16),
    FindNamed(KindByNumber, &'static str),
}

/// The kinds a named find chooses from by number in the oracle's case.
#[derive(Clone, Copy)]
enum KindByNumber {
    Sprt = 0,
    Text = 1,
}

impl KindByNumber {
    fn letters(self) -> &'static [u8; 4] {
        match self {
            KindByNumber::Sprt => b"SPRT",
            KindByNumber::Text => b"TEXT",
        }
    }
}

fn name_field(text: &str) -> [u8; NAME_BYTES] {
    let mut field = [0; NAME_BYTES];
    field[..text.len()].copy_from_slice(text.as_bytes());
    field
}

impl Step {
    fn oracle_bytes(self) -> Vec<u8> {
        let (what, number, name): (i16, i16, &str) = match self {
            Step::Open(name) => (0, 0, name),
            Step::Close(handle) => (1, handle, ""),
            Step::FindNumbered(kind, number) => (2, number, kind),
            Step::FindNamed(kind, name) => (3, kind as i16, name),
        };
        let mut bytes = what.to_le_bytes().to_vec();
        bytes.extend(number.to_le_bytes());
        bytes.extend(name_field(name));
        bytes
    }
}

fn push_word(results: &mut Vec<u8>, word: i16) {
    results.extend(word.to_le_bytes());
}

/// Runs a case's steps on a fresh system, and gives what the oracle reports after each.
fn run_steps(steps: &[Step; STEPS]) -> Vec<u8> {
    let mut resources = ResourceSystem::new(read_library("program", PROGRAM));
    let mut memory = Memory::default();
    let mut results = Vec::new();
    for step in steps {
        let mut name = name_field("");
        let found = match *step {
            Step::Open(library) => {
                let handle = msopen_res_file(&mut resources, &mut StandInFiles, library.as_bytes());
                push_word(&mut results, handle as i16);
                None
            }
            Step::Close(handle) => {
                close_resource_dll(&mut resources, handle as u16);
                None
            }
            Step::FindNumbered(kind, number) => {
                name = name_field(kind);
                let kind: &[u8; 4] = kind.as_bytes().try_into().expect("a kind has four letters");
                Some(msget_resource(&resources, &mut memory, kind, number))
            }
            Step::FindNamed(kind, wanted) => {
                name = name_field(wanted);
                Some(msget_named_resource(
                    &resources,
                    &mut memory,
                    kind.letters(),
                    &mut name,
                ))
            }
        };
        let open = resources.open_libraries();
        push_word(&mut results, open.len() as i16);
        for handle in open {
            push_word(&mut results, handle as i16);
        }
        if let Some(resource) = found {
            let is_released = push_found(&mut results, &mut memory, resource);
            results.extend(name);
            push_word(&mut results, i16::from(is_released));
        }
    }
    results
}

/// Whether a find found its resource, its size and its first bytes; then releases it and
/// gives whether its memory was given back.
fn push_found(results: &mut Vec<u8>, memory: &mut Memory, resource: FarPointer) -> bool {
    let is_found = resource != FarPointer::NONE;
    push_word(results, i16::from(is_found));
    let mut shown = [0; SHOWN_BYTES];
    let mut size = 0;
    if is_found {
        let bytes = memory.bytes(mslock_resource(resource), "test");
        let count = bytes.len().min(SHOWN_BYTES);
        shown[..count].copy_from_slice(&bytes[..count]);
        size = block_size(memory, resource);
        msunlock_resource(resource);
        msrelease_resource(memory, resource);
    }
    results.extend((size as i32).to_le_bytes());
    results.extend(shown);
    is_found && !memory.is_lent(resource)
}

fn cases() -> Vec<[Step; STEPS]> {
    use KindByNumber::{Sprt, Text};
    use Step::{Close, FindNamed, FindNumbered, Open};
    vec![
        [
            Open("LIBA.DLL"),
            Open("libb.dll"),
            FindNumbered("SPRT", 1),
            FindNumbered("SPRT", 2),
            FindNumbered("SPRT", 3),
            FindNumbered("SPRT", 4),
            FindNamed(Text, "abandon"),
            FindNamed(Text, "new world"),
            FindNamed(Text, "king's men"),
            FindNamed(Text, "missing"),
            FindNumbered("CVPC", 7),
            FindNamed(Sprt, "abandon"),
        ],
        [
            Open("LIBC.DLL"),
            Open("LIBA.DLL"),
            Open("LIBB.DLL"),
            Close(2),
            FindNumbered("SPRT", 2),
            FindNumbered("SPRT", 3),
            Open("NOPE.DLL"),
            Close(99),
            FindNumbered("SPRT", -2),
            FindNamed(Text, "NEW.WORLD"),
            FindNumbered("TEXT", 1),
            FindNumbered("sprt", 4),
        ],
        [
            FindNumbered("SPRT", 1),
            FindNumbered("SPRT", 2),
            FindNamed(Text, "ABANDON"),
            Close(1),
            Open("LIBB.DLL"),
            FindNamed(Text, "ABANDON"),
            Close(1),
            FindNumbered("SPRT", 3),
            Open("LIBC.DLL"),
            FindNumbered("SPRT", 3),
            FindNumbered("CVPC", 7),
            FindNumbered("SPRT", 0),
        ],
        [
            Open("LIBA.DLL"),
            Open("LIBB.DLL"),
            Open("LIBC.DLL"),
            Close(3),
            Close(1),
            FindNumbered("SPRT", 3),
            FindNumbered("SPRT", 1),
            Close(2),
            Open("LIBA.DLL"),
            FindNumbered("SPRT", 2),
            FindNamed(Text, "king.s men"),
            FindNamed(Text, "KING_S_MEN"),
        ],
    ]
}

#[test]
fn the_resource_routines_match_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for steps in cases() {
        for step in steps {
            oracle_input.extend(step.oracle_bytes());
        }
        ported_results.extend(run_steps(&steps));
    }
    assert_drawing_matches_original("MSGetResource", &oracle_input, &ported_results);
}

const CASE_PICTURE: i16 = 5000;
const PICTURE_BYTES: usize = 256;
const PICTURE_HEADER_BYTES: usize = 25;
const SHOWN_PIXEL_BYTES: usize = PICTURE_BYTES - PICTURE_HEADER_BYTES;
const EARLIER_MEMORY_BYTES: u32 = 16;

/// What a sprite holds before it is loaded: no memory, memory it does not hold in place,
/// or memory it holds.
#[derive(Clone, Copy, PartialEq)]
enum EarlierMemory {
    None,
    Kept,
    Held,
}

/// A picture as the game's libraries keep it: its header, then its rows, each its first
/// column, its count of pixels and the pixels.
struct Picture {
    hot_spot: (i16, i16),
    bounds: [i16; 4],
    area: [i16; 4],
    key: u8,
    rows: Vec<(u16, Vec<u8>)>,
    trailing: Vec<u8>,
}

impl Picture {
    fn rows_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        for (first_column, pixels) in &self.rows {
            bytes.extend(first_column.to_le_bytes());
            bytes.extend((pixels.len() as u16).to_le_bytes());
            bytes.extend(pixels);
        }
        bytes.extend(&self.trailing);
        bytes
    }

    fn bytes(&self) -> Vec<u8> {
        let rows = self.rows_bytes();
        assert_ne!(
            rows.len() as u32,
            EARLIER_MEMORY_BYTES,
            "a picture's memory must differ in size from the sprite's earlier memory"
        );
        let mut bytes = Vec::new();
        bytes.extend(self.hot_spot.0.to_le_bytes());
        bytes.extend(self.hot_spot.1.to_le_bytes());
        for edge in self.bounds.iter().chain(&self.area) {
            bytes.extend(edge.to_le_bytes());
        }
        bytes.push(self.key);
        bytes.extend((rows.len() as u32).to_le_bytes());
        bytes.extend(rows);
        assert!(bytes.len() <= PICTURE_BYTES, "a case's picture is too long");
        bytes
    }
}

struct PictureCase {
    earlier: EarlierMemory,
    number: i16,
    picture: Picture,
}

impl PictureCase {
    fn oracle_bytes(&self) -> Vec<u8> {
        let picture = self.picture.bytes();
        let mut bytes = Vec::new();
        for word in [
            i16::from(self.earlier != EarlierMemory::None),
            i16::from(self.earlier == EarlierMemory::Held),
            self.number,
            picture.len() as i16,
        ] {
            bytes.extend(word.to_le_bytes());
        }
        let mut field = [0; PICTURE_BYTES];
        field[..picture.len()].copy_from_slice(&picture);
        bytes.extend(field);
        bytes
    }

    /// Loads the case's sprite, and gives what the oracle reports of it.
    fn run(&self) -> Vec<u8> {
        let picture = self.picture.bytes();
        let mut program: Vec<StandIn> = PROGRAM.to_vec();
        program.push(StandIn {
            kind: "SPRT",
            known: Known::Number(CASE_PICTURE),
            contents: &picture,
        });
        let resources = ResourceSystem::new(
            ResourceLibrary::read("program", library_bytes(&program))
                .unwrap_or_else(|error| panic!("{error}")),
        );
        let mut memory = Memory::default();
        let mut sprite = Sprite::EMPTY;
        if self.earlier != EarlierMemory::None {
            sprite.handle = msallocate_handle(&mut memory, EARLIER_MEMORY_BYTES) as i16;
        }
        if self.earlier == EarlierMemory::Held {
            sprite.pixels = mshlock(&memory, sprite.handle as u16);
        }
        let earlier_memory = mshlock(&memory, sprite.handle as u16);

        sprite_init(&resources, &mut memory, &mut sprite, self.number);

        let mut results = Vec::new();
        push_word(&mut results, sprite.hot_spot.x);
        push_word(&mut results, sprite.hot_spot.y);
        for area in [sprite.bounds, sprite.area] {
            for edge in [area.left, area.top, area.right, area.bottom] {
                push_word(&mut results, edge);
            }
        }
        push_word(&mut results, i16::from(sprite.key));
        push_word(&mut results, i16::from(sprite.handle != 0));
        push_word(&mut results, i16::from(sprite.pixels != FarPointer::NONE));
        let is_earlier_memory_kept = earlier_memory != FarPointer::NONE
            && memory.is_lent(earlier_memory)
            && block_size(&memory, earlier_memory) == EARLIER_MEMORY_BYTES;
        let is_earlier_memory_freed = earlier_memory != FarPointer::NONE && !is_earlier_memory_kept;
        push_word(&mut results, i16::from(is_earlier_memory_freed));
        let blocks_the_sprite_holds = usize::from(sprite.handle != 0)
            + usize::from(
                is_earlier_memory_kept && earlier_memory != mshlock(&memory, sprite.handle as u16),
            );
        let is_resource_released =
            self.number == CASE_PICTURE && memory.lent_block_count() == blocks_the_sprite_holds;
        push_word(&mut results, i16::from(is_resource_released));
        let mut shown = [0; SHOWN_PIXEL_BYTES];
        if sprite.pixels != FarPointer::NONE {
            let pixels = memory.bytes(sprite.pixels, "test");
            let count = pixels.len().min(SHOWN_PIXEL_BYTES);
            shown[..count].copy_from_slice(&pixels[..count]);
        }
        results.extend(shown);
        results
    }
}

fn pixels(first: u8, count: u8) -> Vec<u8> {
    (0..count)
        .map(|step| first.wrapping_add(step.wrapping_mul(37)))
        .collect()
}

fn picture_cases() -> Vec<PictureCase> {
    let two_rows = || Picture {
        hot_spot: (-3, 7),
        bounds: [-1, -2, 10, 20],
        area: [0, 0, 3, 2],
        key: 0xfe,
        rows: vec![(0, vec![1, 2, 3]), (1, vec![4, 5])],
        trailing: Vec::new(),
    };
    let mut cases = Vec::new();
    for earlier in [
        EarlierMemory::None,
        EarlierMemory::Kept,
        EarlierMemory::Held,
    ] {
        for number in [CASE_PICTURE, CASE_PICTURE + 1, 0, -1] {
            cases.push(PictureCase {
                earlier,
                number,
                picture: two_rows(),
            });
        }
    }
    let pictures = [
        Picture {
            hot_spot: (0, 0),
            bounds: [0, 0, 0, 0],
            area: [4, 9, 4, 9],
            key: 0,
            rows: Vec::new(),
            trailing: Vec::new(),
        },
        Picture {
            hot_spot: (i16::MIN, i16::MAX),
            bounds: [i16::MAX, i16::MIN, -1, 1],
            area: [2, 5, 1, 2],
            key: 0xff,
            rows: Vec::new(),
            trailing: vec![9, 8, 7, 6, 5, 4],
        },
        Picture {
            hot_spot: (12, -12),
            bounds: [3, 4, 5, 6],
            area: [-2, -3, 40, 2],
            key: 0x80,
            rows: vec![
                (0, pixels(10, 40)),
                (7, Vec::new()),
                (0xffff, pixels(200, 1)),
                (3, pixels(0, 60)),
                (40, pixels(99, 77)),
            ],
            trailing: vec![0xaa, 0xbb],
        },
        Picture {
            hot_spot: (1, 2),
            bounds: [0, 0, 8, 1],
            area: [0, 0, 8, 1],
            key: 0x7f,
            rows: vec![(2, pixels(0xf0, 6))],
            trailing: pixels(1, 20),
        },
        Picture {
            hot_spot: (-1, -1),
            bounds: [0, 0, 1, 3],
            area: [0, 0, 1, 3],
            key: 1,
            rows: vec![(0, Vec::new()), (0, Vec::new()), (0, Vec::new())],
            trailing: Vec::new(),
        },
        Picture {
            hot_spot: (0, 1),
            bounds: [0, 0, 1, 3],
            area: [0, 0, 1, 3],
            key: 2,
            rows: vec![(0, vec![0xff]), (0xffff, Vec::new()), (0, Vec::new())],
            trailing: Vec::new(),
        },
    ];
    for picture in pictures {
        cases.push(PictureCase {
            earlier: EarlierMemory::Held,
            number: CASE_PICTURE,
            picture,
        });
    }
    cases
}

#[test]
fn loading_a_sprite_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in picture_cases() {
        oracle_input.extend(case.oracle_bytes());
        ported_results.extend(case.run());
    }
    assert_drawing_matches_original("Sprite_Init", &oracle_input, &ported_results);
}

#[test]
fn holding_a_sprite_in_place_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for earlier in [
        EarlierMemory::None,
        EarlierMemory::Kept,
        EarlierMemory::Held,
    ] {
        for is_unlocked in [false, true] {
            for word in [
                i16::from(earlier != EarlierMemory::None),
                i16::from(earlier == EarlierMemory::Held),
                i16::from(is_unlocked),
            ] {
                oracle_input.extend(word.to_le_bytes());
            }
            let mut memory = Memory::default();
            let mut sprite = Sprite::EMPTY;
            if earlier != EarlierMemory::None {
                sprite.handle = msallocate_handle(&mut memory, EARLIER_MEMORY_BYTES) as i16;
            }
            if earlier == EarlierMemory::Held {
                sprite.pixels = mshlock(&memory, sprite.handle as u16);
            }
            if is_unlocked {
                sprite_unlock(&mut sprite);
            } else {
                sprite_lock(&memory, &mut sprite);
            }
            push_word(
                &mut ported_results,
                i16::from(sprite.pixels != FarPointer::NONE),
            );
            let is_at_its_memory =
                sprite.handle != 0 && sprite.pixels == mshlock(&memory, sprite.handle as u16);
            push_word(&mut ported_results, i16::from(is_at_its_memory));
        }
    }
    assert_drawing_matches_original("Sprite_Lock", &oracle_input, &ported_results);
}
