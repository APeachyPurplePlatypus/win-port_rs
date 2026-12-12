//! The original's picture decoder: the LZW codes of a picture resource, as GIF files hold
//! them, unpacked into the rows of a surface.
//!
//! A code is kept doubled, as the original kept it: doubled, it is the code's byte place in
//! a table of words, and the tables the decoder leaves in memory hold prefixes that way.

use colonization_rules::far_pointer::FarPointer;

use crate::memory::{msallocate_handle, msdispose_handle, mshlock, mshunlock, Memory};

const ROUTINE: &str = "asm_lzw_decode";

/// The decoder's tables: for each string, the doubled code of the string one shorter, its
/// last byte (in the low byte of its word) and its length. Each has a word for each of the
/// 4096 codes, the three one after another in one block.
const TABLE_WORDS: usize = 0x1000;
const PREFIX_TABLE: usize = 0;
const SUFFIX_TABLE: usize = TABLE_WORDS;
const LENGTH_TABLE: usize = 2 * TABLE_WORDS;
const TABLES_BYTES: u32 = 0x6000;
/// The prefix of a string of one byte.
const NO_PREFIX: u16 = 0xffff;
const LONGEST_CODE_BITS: u16 = 12;
/// The doubled code after a picture's clear code, which ends the picture.
const END_OF_INFORMATION_STEP: u16 = 2;
/// How far one doubled code is from the next.
const CODE_STEP: u16 = 2;

/// Why the decoder stopped: a code past the next one to be defined.
pub const STOPPED_AT_AN_UNDEFINED_CODE: i16 = 1;
/// Why the decoder stopped: the code that ends the picture.
pub const STOPPED_AT_THE_END_OF_INFORMATION: i16 = 2;
/// Why the decoder stopped: the first string after a clear code would pass the bitmap's end.
pub const STOPPED_AT_A_FIRST_STRING_PAST_THE_BITMAP: i16 = 3;
/// Why the decoder stopped: a string already defined would pass the bitmap's end.
pub const STOPPED_AT_A_KNOWN_STRING_PAST_THE_BITMAP: i16 = 4;
/// Why the decoder stopped: the string being defined would pass the bitmap's end.
pub const STOPPED_AT_A_NEW_STRING_PAST_THE_BITMAP: i16 = 5;

/// The original's `MSPicDecompress`: unpacks a picture's codes into a surface's pixels,
/// each byte a colour counted from `first_colour`, with tables of its own; gives 1.
#[allow(clippy::too_many_arguments)]
pub fn mspic_decompress(
    memory: &mut Memory,
    source: FarPointer,
    first_colour: u8,
    code_size: i16,
    stride: i16,
    width: i16,
    height: i16,
    pixels: FarPointer,
) -> i16 {
    let handle = msallocate_handle(memory, TABLES_BYTES);
    let tables = mshlock(memory, handle);
    write_tables_of_single_bytes(memory, tables, first_colour);
    asm_lzw_decode(
        memory,
        source,
        pixels,
        tables,
        width,
        height,
        stride,
        code_size as u16,
    );
    mshunlock(handle);
    msdispose_handle(memory, handle);
    1
}

/// Tables in which each code is a string of one byte, its colour counted from
/// `first_colour`.
fn write_tables_of_single_bytes(memory: &mut Memory, tables: FarPointer, first_colour: u8) {
    let words = (0..TABLE_WORDS as u16)
        .map(|_| NO_PREFIX)
        .chain((0..TABLE_WORDS as u16).map(|code| u16::from(first_colour).wrapping_add(code)))
        .chain((0..TABLE_WORDS).map(|_| 1));
    let bytes = memory.bytes_mut(tables, "MSPicDecompress");
    for (place, word) in words.enumerate() {
        bytes[2 * place..2 * place + 2].copy_from_slice(&word.to_le_bytes());
    }
}

/// The original's `asm_lzw_decode`: unpacks the codes at `source` into rows of `width`
/// pixels, `stride` bytes apart, through the tables at `tables`; gives why it stopped.
#[allow(clippy::too_many_arguments)]
pub fn asm_lzw_decode(
    memory: &mut Memory,
    source: FarPointer,
    pixels: FarPointer,
    tables: FarPointer,
    width: i16,
    height: i16,
    stride: i16,
    code_size: u16,
) -> i16 {
    let mut reader = CodeReader::new(memory.bytes(source, ROUTINE).to_vec());
    let mut string_tables = StringTables::read(memory, tables);
    let bitmap_end = i64::from(height as u16) * i64::from(stride as u16) + 1;
    let mut output = Output {
        pixels: memory.bytes_mut(pixels, ROUTINE),
        place: 0,
        end: bitmap_end,
        row_x: 0,
        width,
        gap: stride.wrapping_sub(width),
    };
    let stop = decode(&mut reader, &mut string_tables, &mut output, code_size);
    string_tables.write(memory, tables);
    stop
}

fn decode(
    reader: &mut CodeReader,
    tables: &mut StringTables,
    output: &mut Output,
    code_size: u16,
) -> i16 {
    let clear = (2u32 << code_size) as u16;
    let end_of_information = clear.wrapping_add(END_OF_INFORMATION_STEP);
    let first_free = end_of_information.wrapping_add(CODE_STEP);
    let first_code_bits = code_size + 1;
    let first_mask = ((2u32 << first_code_bits) - 2) as u16;
    let mut code_bits = first_code_bits;
    let mut mask = first_mask;
    let mut previous = clear;
    let mut next_free = first_free;
    loop {
        output.move_what_passed_the_row_on();
        let code = (reader.peek(code_bits) << 1) & mask;
        if code > next_free {
            return STOPPED_AT_AN_UNDEFINED_CODE;
        }
        reader.consume(code_bits);
        if code == end_of_information {
            return STOPPED_AT_THE_END_OF_INFORMATION;
        }
        if code == clear {
            code_bits = first_code_bits;
            mask = first_mask;
            previous = clear;
            next_free = first_free;
            continue;
        }
        if previous == clear {
            if !output.make_room(u32::from(tables.length(code))) {
                return STOPPED_AT_A_FIRST_STRING_PAST_THE_BITMAP;
            }
            previous = code;
            output.write_backwards(tables, code, output.place);
            continue;
        }
        tables.set_prefix(next_free, previous);
        tables.set_length(next_free, tables.length(previous).wrapping_add(1));
        let first_byte_place = if code < next_free {
            if !output.make_room(u32::from(tables.length(code))) {
                return STOPPED_AT_A_KNOWN_STRING_PAST_THE_BITMAP;
            }
            output.write_backwards(tables, code, output.place)
        } else {
            if !output.make_room(u32::from(tables.length(previous)) + 1) {
                return STOPPED_AT_A_NEW_STRING_PAST_THE_BITMAP;
            }
            let last_byte_place = output.place - 1;
            let first_byte_place = output.write_backwards(tables, previous, last_byte_place);
            output.write(last_byte_place, output.read(first_byte_place));
            first_byte_place
        };
        previous = code;
        tables.set_suffix_byte(next_free, output.read(first_byte_place));
        next_free = next_free.wrapping_add(CODE_STEP);
        if next_free > mask && code_bits != LONGEST_CODE_BITS {
            code_bits += 1;
            mask = mask.wrapping_mul(2).wrapping_add(2);
        }
    }
}

/// The codes of a picture, read least significant bit first out of sub-blocks, each led by
/// its length in bytes.
struct CodeReader {
    source: Vec<u8>,
    place: usize,
    sub_block_end: usize,
    buffer: u32,
    buffered_bits: u16,
}

impl CodeReader {
    fn new(source: Vec<u8>) -> Self {
        CodeReader {
            source,
            place: 0,
            sub_block_end: 0,
            buffer: 0,
            buffered_bits: 0,
        }
    }

    /// The low word of the bits read, once at least `bits` of them are.
    fn peek(&mut self, bits: u16) -> u16 {
        while self.buffered_bits < bits {
            if self.place == self.sub_block_end {
                let length = self.next_byte();
                self.sub_block_end = self.place + usize::from(length);
            }
            self.buffer |= u32::from(self.next_byte()) << self.buffered_bits;
            self.buffered_bits += 8;
        }
        self.buffer as u16
    }

    fn consume(&mut self, bits: u16) {
        self.buffer >>= bits;
        self.buffered_bits -= bits;
    }

    fn next_byte(&mut self) -> u8 {
        let byte = *self.source.get(self.place).unwrap_or_else(|| {
            panic!(
                "`{ROUTINE}` reads byte {} of a picture of {}",
                self.place,
                self.source.len()
            )
        });
        self.place += 1;
        byte
    }
}

/// The three tables, as the words of their block.
struct StringTables {
    words: Vec<u16>,
}

impl StringTables {
    fn read(memory: &Memory, tables: FarPointer) -> Self {
        let bytes = &memory.bytes(tables, ROUTINE)[..TABLES_BYTES as usize];
        let words = bytes
            .as_chunks::<2>()
            .0
            .iter()
            .map(|&pair| u16::from_le_bytes(pair))
            .collect();
        StringTables { words }
    }

    fn write(&self, memory: &mut Memory, tables: FarPointer) {
        let bytes = memory.bytes_mut(tables, ROUTINE);
        for (place, word) in self.words.iter().enumerate() {
            bytes[2 * place..2 * place + 2].copy_from_slice(&word.to_le_bytes());
        }
    }

    fn prefix(&self, code: u16) -> u16 {
        self.words[self.place_of(PREFIX_TABLE, code)]
    }

    fn suffix_byte(&self, code: u16) -> u8 {
        self.words[self.place_of(SUFFIX_TABLE, code)] as u8
    }

    fn length(&self, code: u16) -> u16 {
        self.words[self.place_of(LENGTH_TABLE, code)]
    }

    fn set_prefix(&mut self, code: u16, prefix: u16) {
        let place = self.place_of(PREFIX_TABLE, code);
        self.words[place] = prefix;
    }

    fn set_suffix_byte(&mut self, code: u16, byte: u8) {
        let place = self.place_of(SUFFIX_TABLE, code);
        self.words[place] = (self.words[place] & 0xff00) | u16::from(byte);
    }

    fn set_length(&mut self, code: u16, length: u16) {
        let place = self.place_of(LENGTH_TABLE, code);
        self.words[place] = length;
    }

    /// Where a code's word of a table is among the block's words; a code past the table's
    /// end reaches into the table after it, as in the original.
    fn place_of(&self, table: usize, code: u16) -> usize {
        let place = table + usize::from(code >> 1);
        assert!(
            place < self.words.len(),
            "`{ROUTINE}` reaches code {code:#x} of a table, past the end of its tables"
        );
        place
    }
}

/// The bitmap the strings are written into, and where the next string ends.
struct Output<'a> {
    pixels: &'a mut [u8],
    /// Where the last string written ends: one past its last byte.
    place: i64,
    /// One past the last byte the decoder lets a string end at.
    end: i64,
    /// How far into its row the last string ends.
    row_x: i16,
    width: i16,
    /// The bytes between the end of a row's pixels and the start of the next row.
    gap: i16,
}

impl Output<'_> {
    /// Where the last string ran past the end of its row, moves the part past it on to the
    /// next row, as far as the gap between them.
    fn move_what_passed_the_row_on(&mut self) {
        if self.row_x < self.width {
            return;
        }
        self.row_x = self.row_x.wrapping_sub(self.width);
        if self.gap == 0 {
            return;
        }
        let from_end = self.place;
        self.place += i64::from(self.gap);
        for back in 1..=i64::from(self.row_x as u16) {
            let byte = self.read(from_end - back);
            self.write(self.place - back, byte);
        }
    }

    /// Moves the end on by a string's length; whether the string fits the bitmap.
    fn make_room(&mut self, length: u32) -> bool {
        self.place += i64::from(length);
        self.row_x = self.row_x.wrapping_add(length as i16);
        self.place < self.end
    }

    /// Writes a code's string backwards from just before `end`, and gives where its first
    /// byte landed.
    fn write_backwards(&mut self, tables: &StringTables, code: u16, end: i64) -> i64 {
        let mut place = end;
        let mut string_code = code;
        loop {
            place -= 1;
            self.write(place, tables.suffix_byte(string_code));
            string_code = tables.prefix(string_code);
            if string_code == NO_PREFIX {
                return place;
            }
        }
    }

    fn read(&self, place: i64) -> u8 {
        self.pixels[self.index(place)]
    }

    fn write(&mut self, place: i64, byte: u8) {
        let index = self.index(place);
        self.pixels[index] = byte;
    }

    fn index(&self, place: i64) -> usize {
        usize::try_from(place)
            .ok()
            .filter(|&index| index < self.pixels.len())
            .unwrap_or_else(|| {
                panic!(
                    "`{ROUTINE}` reaches byte {place} of a bitmap of {}",
                    self.pixels.len()
                )
            })
    }
}
