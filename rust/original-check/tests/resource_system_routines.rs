//! Finding, loading and releasing the game's resources, and opening and closing libraries of
//! them, give the same results as the original's.
//!
//! The original asks the system; its oracle answers from stand-ins over a small fixed set of
//! modules (see `oracle/drawing_groups/resource_system.c`). Here the same modules are written
//! out as Windows 3.1 libraries and read back, so the check covers the reading of the files
//! as well as the routines' own search: the program first, then each open library in the
//! order it was opened.
//!
//! Pictures are loaded into ports whose surfaces lie top-down and bottom-up, with colours put
//! into a table at its start, inside it and past its end, from pictures found and not, into
//! ports that resize and that refuse to.

use colonization_host::memory::{block_size, msallocate_handle, mshlock, Memory};
use colonization_host::picture_loading::grport_load_picture;
use colonization_host::ports::grport_init;
use colonization_host::resource_library::ResourceLibrary;
use colonization_host::resources::{
    close_resource_dll, msget_named_resource, msget_resource, mslock_resource, msopen_res_file,
    msrelease_resource, msunlock_resource, LibraryFiles, ResourceSystem,
};
use colonization_host::sprite_loading::{sprite_init, sprite_lock, sprite_unlock};
use colonization_host::surfaces::{set_wing_orientation, DrawingSystem};
use colonization_rules::drawing::{Port, Sprite};
use colonization_rules::far_pointer::FarPointer;
use colonization_rules::random::RandomGenerator;
use colonization_rules::window_ref::WindowRef;
use original_check::gif_codes::{in_sub_blocks, CodeStream, SubBlocks};
use original_check::{assert_drawing_matches_original, pattern_byte};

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

const LOADED_PICTURE_BYTES: usize = 0x1000;
const CTABLE_BYTES: usize = 0x41e;
const SHOWN_PIXELS: usize = 0x800;
const TABLE_SEED_AT: usize = 0x406;
const MISSING_PICTURE: i16 = 4999;
/// Every case picture carries this many colours, at least as many as any case puts into a
/// table, since the original reads as many as it is asked for from the picture.
const PICTURE_COLOURS: usize = 16;

/// A picture as the game's picture resources keep it: its size, the size of its codes, its
/// colours and its codes.
struct LoadedPicture {
    width: u16,
    height: u16,
    code_size: u16,
    colours: Vec<u8>,
    codes: Vec<u8>,
}

impl LoadedPicture {
    /// A picture of colour indices that repeat in runs and break up, of `code_size` bits.
    fn patterned(width: u16, height: u16, code_size: u16, salt: usize) -> Self {
        let colour_count = 1usize << code_size;
        let indices: Vec<u8> = (0..usize::from(width) * usize::from(height))
            .map(|place| {
                ((place / 3 + usize::from(pattern_byte(place, salt) % 5)) % colour_count) as u8
            })
            .collect();
        let mut codes = CodeStream::new(code_size);
        codes.push_picture(&indices);
        codes.push(codes.end_of_information());
        LoadedPicture {
            width,
            height,
            code_size,
            colours: (0..3 * PICTURE_COLOURS)
                .map(|place| pattern_byte(place, salt + 1))
                .collect(),
            codes: in_sub_blocks(&codes.packed(), SubBlocks::Longest(255)),
        }
    }

    fn bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend(self.width.to_be_bytes());
        bytes.extend(self.height.to_be_bytes());
        bytes.push(self.code_size as u8);
        bytes.push((self.colours.len() / 3 - 1) as u8);
        bytes.extend(&self.colours);
        bytes.extend(&self.codes);
        assert!(
            bytes.len() <= LOADED_PICTURE_BYTES,
            "a case's picture is too long"
        );
        bytes
    }
}

struct LoadCase {
    recommends_bottom_up: bool,
    orientation: i16,
    number: i16,
    resize_refuses: bool,
    first_colour: i16,
    colour_count: i16,
    port_seed: i16,
    generator: u32,
    picture: Vec<u8>,
    table: Vec<u8>,
}

impl LoadCase {
    fn oracle_bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        let recommended_height: i16 = if self.recommends_bottom_up { 1 } else { -1 };
        for word in [
            recommended_height,
            self.orientation,
            self.number,
            i16::from(self.resize_refuses),
            self.first_colour,
            self.colour_count,
            self.port_seed,
            self.picture.len() as i16,
        ] {
            bytes.extend(word.to_le_bytes());
        }
        bytes.extend(self.generator.to_le_bytes());
        let mut picture_field = self.picture.clone();
        picture_field.resize(LOADED_PICTURE_BYTES, 0);
        bytes.extend(picture_field);
        bytes.extend(&self.table);
        bytes
    }

    /// Loads the case's picture, and gives what the oracle reports of it.
    fn run(&self) -> Vec<u8> {
        let mut program: Vec<StandIn> = PROGRAM.to_vec();
        program.push(StandIn {
            kind: "CVPC",
            known: Known::Number(CASE_PICTURE),
            contents: &self.picture,
        });
        let resources = ResourceSystem::new(read_library("program", &program));
        let mut system = DrawingSystem::default();
        system.recommends_bottom_up = self.recommends_bottom_up;
        set_wing_orientation(&mut system, self.orientation);
        system.error_code = -1;
        let table = system.memory.allocate(CTABLE_BYTES);
        system
            .memory
            .bytes_mut(table, "test")
            .copy_from_slice(&self.table);
        let mut random = RandomGenerator {
            state: self.generator,
        };
        let mut port = Port {
            color_seed: self.port_seed,
            ..Port::default()
        };
        let lent_before = system.memory.lent_block_count();
        let resize_refuses = self.resize_refuses;
        let loaded = grport_load_picture(
            &mut system,
            &resources,
            &mut random,
            &mut port,
            |system, port, area| {
                if resize_refuses {
                    return 0;
                }
                grport_init(system, port, Some(area))
            },
            self.number,
            self.first_colour,
            self.colour_count,
            table,
        );
        let mut results = Vec::new();
        for word in [
            loaded,
            system.error_code,
            port.width,
            port.height,
            port.row_bytes,
            port.color_seed,
        ] {
            push_word(&mut results, word);
        }
        results.push(u8::from(port.pixels != FarPointer::NONE));
        results.push(u8::from(port.window != WindowRef::NONE));
        let mut shown = vec![0; SHOWN_PIXELS];
        if port.pixels != FarPointer::NONE {
            let pixel_bytes = (port.row_bytes as usize * port.height as usize).min(SHOWN_PIXELS);
            shown[..pixel_bytes]
                .copy_from_slice(&system.memory.bytes(port.pixels, "test")[..pixel_bytes]);
        }
        results.extend(shown);
        results.extend(&system.memory.bytes(table, "test")[..CTABLE_BYTES]);
        results.extend(random.state.to_le_bytes());
        let port_blocks = 2 * usize::from(port.window != WindowRef::NONE)
            + usize::from(port.pixels != FarPointer::NONE);
        let resources_held = system.memory.lent_block_count() - lent_before - port_blocks;
        push_word(&mut results, resources_held as i16);
        results
    }
}

fn table_bytes(salt: usize) -> Vec<u8> {
    let mut bytes: Vec<u8> = (0..CTABLE_BYTES)
        .map(|place| pattern_byte(place, salt))
        .collect();
    bytes[TABLE_SEED_AT..TABLE_SEED_AT + 2].copy_from_slice(&321_i16.to_le_bytes());
    bytes
}

/// Pictures of rows that fill their stride and that leave a gap, of every orientation,
/// with colour ranges that start at the first colour, inside the table and near its end.
fn load_cases() -> Vec<LoadCase> {
    let pictures = [
        LoadedPicture::patterned(24, 10, 4, 1),
        LoadedPicture::patterned(13, 7, 2, 2),
        LoadedPicture::patterned(1, 1, 1, 3),
    ];
    let orientations = [(false, 1), (true, -1), (true, 0), (false, 0)];
    let colour_ranges = [(0, 16), (10, 5), (250, 10), (0, 0)];
    let mut cases = Vec::new();
    for (number, picture) in pictures.iter().enumerate() {
        for (recommends_bottom_up, orientation) in orientations {
            for (first_colour, colour_count) in colour_ranges {
                let salt = cases.len();
                cases.push(LoadCase {
                    recommends_bottom_up,
                    orientation,
                    number: CASE_PICTURE,
                    resize_refuses: false,
                    first_colour,
                    colour_count,
                    port_seed: [0, 321][salt % 2],
                    generator: [7, 0xdead_beef][(salt / 2) % 2],
                    picture: picture.bytes(),
                    table: table_bytes(salt + number),
                });
            }
        }
    }
    for (number, resize_refuses) in [(MISSING_PICTURE, false), (CASE_PICTURE, true)] {
        cases.push(LoadCase {
            recommends_bottom_up: false,
            orientation: 1,
            number,
            resize_refuses,
            first_colour: 0,
            colour_count: 16,
            port_seed: 0,
            generator: 7,
            picture: pictures[0].bytes(),
            table: table_bytes(90),
        });
    }
    cases
}

#[test]
fn loading_a_picture_into_a_port_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for case in load_cases() {
        oracle_input.extend(case.oracle_bytes());
        ported_results.extend(case.run());
    }
    assert_drawing_matches_original("GRPort_LoadPicture", &oracle_input, &ported_results);
}
