//! Unpacking a picture's LZW codes into a surface's rows gives the same bitmap, the same
//! tables and the same reason for stopping as the original's decoder.
//!
//! The pictures are encoded here, as GIF files encode them, from patterns that make short
//! strings, long runs and strings that repeat themselves, at every code size, with rows
//! that fill their stride, leave a gap after them or are wider than it. Hand-made streams
//! reach each other way the decoder stops: a code not yet defined, and strings that would
//! pass the bitmap's end. Streams that would have the decoder read past the picture's bytes
//! or define a 4097th code are left out: the original reads and writes past its memory
//! there, where the port stops.

use colonization_host::memory::Memory;
use colonization_host::picture_decoding::{asm_lzw_decode, mspic_decompress};
use colonization_rules::far_pointer::FarPointer;
use original_check::gif_codes::{in_sub_blocks, CodeStream, SubBlocks};
use original_check::{assert_drawing_matches_original, pattern_byte};

const SOURCE_BYTES: usize = 0x6000;
const BITMAP_BYTES: usize = 0x3000;
const TABLE_WORDS: usize = 0x1000;
const TABLES_BYTES: usize = 3 * TABLE_WORDS * 2;
const LONGEST_SUB_BLOCK: usize = 255;
const BITMAP_PATTERN_SALT: usize = 41;

/// A picture to decode: its size, where its rows are, its codes and the colour its index
/// nought stands for.
struct DecodeCase {
    width: i16,
    height: i16,
    stride: i16,
    code_size: u16,
    first_colour: u8,
    source: Vec<u8>,
}

impl DecodeCase {
    fn new(geometry: (i16, i16, i16), code_size: u16, first_colour: u8) -> Self {
        let (width, height, stride) = geometry;
        DecodeCase {
            width,
            height,
            stride,
            code_size,
            first_colour,
            source: Vec::new(),
        }
    }

    fn with_codes(mut self, codes: &CodeStream, cut: SubBlocks) -> Self {
        self.source = in_sub_blocks(&codes.packed(), cut);
        assert!(
            self.source.len() <= SOURCE_BYTES,
            "a case's codes are too many"
        );
        self.source.resize(SOURCE_BYTES, 0);
        self
    }

    fn oracle_bytes(&self, number: usize) -> Vec<u8> {
        let mut bytes = Vec::new();
        for word in [
            self.width,
            self.height,
            self.stride,
            self.code_size as i16,
            i16::from(self.first_colour),
        ] {
            bytes.extend(word.to_le_bytes());
        }
        bytes.extend(&self.source);
        bytes.extend(bitmap_before(number));
        bytes
    }

    fn pixel_count(&self) -> usize {
        self.width as usize * self.height as usize
    }
}

fn bitmap_before(number: usize) -> Vec<u8> {
    (0..BITMAP_BYTES)
        .map(|place| pattern_byte(place, BITMAP_PATTERN_SALT + number))
        .collect()
}

/// Colour indices that make the decoder's strings short, long or repeat themselves.
#[derive(Clone, Copy)]
enum Pattern {
    Noise,
    Runs(usize),
    OneColour,
    Stripes,
}

fn indices(pattern: Pattern, count: usize, code_size: u16, salt: usize) -> Vec<u8> {
    let colours = 1usize << code_size;
    (0..count)
        .map(|place| {
            let index = match pattern {
                Pattern::Noise => usize::from(noise_byte(place, salt)),
                Pattern::Runs(run) => place / run + salt,
                Pattern::OneColour => salt,
                Pattern::Stripes => place % 7,
            };
            (index % colours) as u8
        })
        .collect()
}

/// A byte that looks random, so that few strings repeat and the codes stay short: a
/// pattern that steps evenly would repeat and compress.
fn noise_byte(place: usize, salt: usize) -> u8 {
    let mut mixed = (place as u32 ^ (salt as u32).rotate_left(16)).wrapping_mul(0x9e37_79b1);
    mixed ^= mixed >> 15;
    mixed = mixed.wrapping_mul(0x85eb_ca77);
    mixed ^= mixed >> 13;
    (mixed >> 8) as u8
}

/// Rows that fill their stride, rows with a gap after them, rows wider than their stride
/// and rows of one pixel.
const GEOMETRIES: [(i16, i16, i16); 5] = [
    (16, 8, 16),
    (13, 9, 16),
    (20, 6, 17),
    (1, 30, 4),
    (40, 40, 40),
];
const FIRST_COLOURS: [u8; 4] = [0, 7, 200, 255];

fn encoded_cases() -> Vec<DecodeCase> {
    let patterns = [
        Pattern::Noise,
        Pattern::Runs(5),
        Pattern::OneColour,
        Pattern::Stripes,
    ];
    let cuts = [
        SubBlocks::Longest(LONGEST_SUB_BLOCK),
        SubBlocks::Longest(1),
        SubBlocks::Longest(7),
        SubBlocks::EmptyAfter(3),
    ];
    let mut cases = Vec::new();
    for code_size in 1..=8 {
        for (number, geometry) in GEOMETRIES.into_iter().enumerate() {
            let salt = cases.len();
            let pattern = patterns[(number + usize::from(code_size)) % patterns.len()];
            let cut = cuts[cases.len() % cuts.len()];
            let first_colour = FIRST_COLOURS[cases.len() % FIRST_COLOURS.len()];
            let case = DecodeCase::new(geometry, code_size, first_colour);
            let mut codes = CodeStream::new(code_size);
            codes.push_picture(&indices(pattern, case.pixel_count(), code_size, salt));
            codes.push(codes.end_of_information());
            cases.push(case.with_codes(&codes, cut));
        }
    }
    cases
}

/// A picture of noise long enough for the codes to reach 12 bits and every code to be
/// defined, more than once.
fn longest_codes_case() -> DecodeCase {
    let case = DecodeCase::new((96, 120, 100), 8, 3);
    let mut codes = CodeStream::new(8);
    codes.push_picture(&indices(Pattern::Noise, case.pixel_count(), 8, 5));
    codes.push(codes.end_of_information());
    case.with_codes(&codes, SubBlocks::Longest(LONGEST_SUB_BLOCK))
}

/// What follows a whole picture in a stream that runs on past it.
#[derive(Clone, Copy)]
enum PastTheEnd {
    /// A clear code and a colour's.
    FirstString,
    /// A colour's code.
    KnownString,
    /// The code of the string being defined.
    NewString,
    /// Nothing: the picture is short a few pixels, and ends.
    ShortPicture,
}

fn past_the_end_cases() -> Vec<DecodeCase> {
    let mut cases = Vec::new();
    for past in [
        PastTheEnd::FirstString,
        PastTheEnd::KnownString,
        PastTheEnd::NewString,
        PastTheEnd::ShortPicture,
    ] {
        for (number, geometry) in GEOMETRIES.into_iter().enumerate() {
            let code_size = 3;
            let case = DecodeCase::new(geometry, code_size, FIRST_COLOURS[number % 4]);
            let pattern = [Pattern::Noise, Pattern::Runs(3)][number % 2];
            let pixel_count = match past {
                PastTheEnd::ShortPicture => case.pixel_count() - 3,
                _ => case.pixel_count(),
            };
            let mut codes = CodeStream::new(code_size);
            codes.push_picture(&indices(pattern, pixel_count, code_size, number));
            match past {
                PastTheEnd::FirstString => {
                    codes.push(codes.clear());
                    codes.push(2);
                }
                PastTheEnd::KnownString => codes.push(5),
                PastTheEnd::NewString => codes.push(codes.next_free()),
                PastTheEnd::ShortPicture => {}
            }
            codes.push(codes.end_of_information());
            cases.push(case.with_codes(&codes, SubBlocks::Longest(LONGEST_SUB_BLOCK)));
        }
    }
    cases
}

/// Streams that reach the decoder's other edges: a code past the next one to be defined,
/// after a clear and later; the first code after a clear being a string defined before
/// it; a stream that does not open with a clear code.
fn hand_made_cases() -> Vec<DecodeCase> {
    let geometry = (13, 9, 16);
    let code_size = 2;
    let mut cases = Vec::new();

    let mut undefined_after_clear = CodeStream::new(code_size);
    undefined_after_clear.push(undefined_after_clear.clear());
    undefined_after_clear.push(undefined_after_clear.next_free() + 1);
    cases.push(undefined_after_clear);

    let mut undefined_later = CodeStream::new(code_size);
    undefined_later.push(undefined_later.clear());
    for code in [1, 2, 3, 6] {
        undefined_later.push(code);
    }
    undefined_later.push(undefined_later.next_free() + 1);
    cases.push(undefined_later);

    let mut stale_first_code = CodeStream::new(code_size);
    stale_first_code.push(stale_first_code.clear());
    for code in [1, 2, 3, 6, 7] {
        stale_first_code.push(code);
    }
    stale_first_code.push(stale_first_code.clear());
    stale_first_code.push(stale_first_code.next_free());
    stale_first_code.push(0);
    stale_first_code.push(stale_first_code.end_of_information());
    cases.push(stale_first_code);

    let mut no_opening_clear = CodeStream::new(code_size);
    for code in [3, 1, 6, 6, 8] {
        no_opening_clear.push(code);
    }
    no_opening_clear.push(no_opening_clear.end_of_information());
    cases.push(no_opening_clear);

    cases
        .iter()
        .map(|codes| {
            DecodeCase::new(geometry, code_size, 9)
                .with_codes(codes, SubBlocks::Longest(LONGEST_SUB_BLOCK))
        })
        .collect()
}

fn all_cases() -> Vec<DecodeCase> {
    let mut cases = encoded_cases();
    cases.push(longest_codes_case());
    cases.extend(past_the_end_cases());
    cases.extend(hand_made_cases());
    cases
}

/// The tables `MSPicDecompress` prepares: each code a string of one byte.
fn tables_of_single_bytes(first_colour: u8) -> Vec<u8> {
    let prefixes = (0..TABLE_WORDS).map(|_| 0xffff);
    let suffixes = (0..TABLE_WORDS as u16).map(|code| u16::from(first_colour).wrapping_add(code));
    let lengths = (0..TABLE_WORDS).map(|_| 1);
    prefixes
        .chain(suffixes)
        .chain(lengths)
        .flat_map(u16::to_le_bytes)
        .collect()
}

fn lend(memory: &mut Memory, contents: &[u8]) -> FarPointer {
    let block = memory.allocate(contents.len());
    memory.bytes_mut(block, "test").copy_from_slice(contents);
    block
}

#[test]
fn asm_lzw_decode_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (number, case) in all_cases().iter().enumerate() {
        let mut memory = Memory::default();
        let source = lend(&mut memory, &case.source);
        let pixels = lend(&mut memory, &bitmap_before(number));
        let tables = lend(&mut memory, &tables_of_single_bytes(case.first_colour));
        let stop = asm_lzw_decode(
            &mut memory,
            source,
            pixels,
            tables,
            case.width,
            case.height,
            case.stride,
            case.code_size,
        );
        oracle_input.extend(case.oracle_bytes(number));
        ported_results.extend(stop.to_le_bytes());
        ported_results.extend(memory.bytes(pixels, "test"));
        ported_results.extend(&memory.bytes(tables, "test")[..TABLES_BYTES]);
    }
    assert_drawing_matches_original("asm_lzw_decode", &oracle_input, &ported_results);
}

#[test]
fn mspic_decompress_matches_the_original() {
    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for (number, case) in all_cases().iter().enumerate() {
        let mut memory = Memory::default();
        let source = lend(&mut memory, &case.source);
        let pixels = lend(&mut memory, &bitmap_before(number));
        let made = mspic_decompress(
            &mut memory,
            source,
            case.first_colour,
            case.code_size as i16,
            case.stride,
            case.width,
            case.height,
            pixels,
        );
        oracle_input.extend(case.oracle_bytes(number));
        ported_results.extend(made.to_le_bytes());
        ported_results.extend(memory.bytes(pixels, "test"));
        let tables_lent = memory.lent_block_count() - 2;
        ported_results.extend((tables_lent as i16).to_le_bytes());
    }
    assert_drawing_matches_original("MSPicDecompress", &oracle_input, &ported_results);
}

/// Which way each case stops, so the cases are seen to reach every one.
#[test]
fn the_cases_reach_every_way_the_decoder_stops() {
    let mut stops = Vec::new();
    for (number, case) in all_cases().iter().enumerate() {
        let mut memory = Memory::default();
        let source = lend(&mut memory, &case.source);
        let pixels = lend(&mut memory, &bitmap_before(number));
        let tables = lend(&mut memory, &tables_of_single_bytes(case.first_colour));
        stops.push(asm_lzw_decode(
            &mut memory,
            source,
            pixels,
            tables,
            case.width,
            case.height,
            case.stride,
            case.code_size,
        ));
    }
    for stop in 1..=5 {
        assert!(stops.contains(&stop), "no case stops with {stop}");
    }
}
