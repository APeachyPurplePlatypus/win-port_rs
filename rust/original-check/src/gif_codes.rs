//! The codes of the game's pictures, written as GIF files write them, for cases of the
//! routines that read them.

use std::collections::HashMap;

const MOST_CODES: u16 = 0x1000;
const LONGEST_CODE_BITS: u16 = 12;

/// The codes of a picture as the decoder will read them: each with the number of bits the
/// decoder reads it in, which grows as the decoder defines strings.
pub struct CodeStream {
    code_size: u16,
    codes: Vec<(u16, u16)>,
    code_bits: u16,
    next_free: u16,
    is_after_a_clear: bool,
}

impl CodeStream {
    /// No codes yet, for colour indices of `code_size` bits.
    pub fn new(code_size: u16) -> Self {
        CodeStream {
            code_size,
            codes: Vec::new(),
            code_bits: code_size + 1,
            next_free: (1 << code_size) + 2,
            is_after_a_clear: true,
        }
    }

    /// The code that forgets the strings defined so far.
    pub fn clear(&self) -> u16 {
        1 << self.code_size
    }

    /// The code that ends the picture.
    pub fn end_of_information(&self) -> u16 {
        self.clear() + 1
    }

    /// The code the decoder will define next.
    pub fn next_free(&self) -> u16 {
        self.next_free
    }

    /// Adds a code, and follows the strings the decoder defines on reading it.
    pub fn push(&mut self, code: u16) {
        self.codes.push((code, self.code_bits));
        if code == self.clear() {
            self.code_bits = self.code_size + 1;
            self.next_free = self.clear() + 2;
            self.is_after_a_clear = true;
        } else if code == self.end_of_information() {
        } else if self.is_after_a_clear {
            self.is_after_a_clear = false;
        } else {
            self.next_free += 1;
            if self.next_free > (1 << self.code_bits) - 1 && self.code_bits != LONGEST_CODE_BITS {
                self.code_bits += 1;
            }
        }
    }

    /// Adds the codes of a picture's colour indices, encoded as GIF files encode them,
    /// clearing the strings when all codes are defined.
    pub fn push_picture(&mut self, indices: &[u8]) {
        self.push(self.clear());
        let mut strings: HashMap<(u16, u8), u16> = HashMap::new();
        let mut next_free = self.clear() + 2;
        let mut current = u16::from(indices[0]);
        for &index in &indices[1..] {
            if let Some(&longer) = strings.get(&(current, index)) {
                current = longer;
                continue;
            }
            self.push(current);
            if next_free < MOST_CODES {
                strings.insert((current, index), next_free);
                next_free += 1;
            } else {
                self.push(self.clear());
                strings.clear();
                next_free = self.clear() + 2;
            }
            current = u16::from(index);
        }
        self.push(current);
    }

    /// The codes packed least significant bit first.
    pub fn packed(&self) -> Vec<u8> {
        let mut bytes = Vec::new();
        let mut buffer: u32 = 0;
        let mut buffered_bits = 0;
        for &(code, bits) in &self.codes {
            buffer |= u32::from(code) << buffered_bits;
            buffered_bits += bits;
            while buffered_bits >= 8 {
                bytes.push(buffer as u8);
                buffer >>= 8;
                buffered_bits -= 8;
            }
        }
        bytes.push(buffer as u8);
        bytes
    }
}

/// How the packed codes are cut into sub-blocks.
#[derive(Clone, Copy)]
pub enum SubBlocks {
    /// Of at most so many bytes each.
    Longest(usize),
    /// One of so many bytes, then one of none, after which the decoder takes every byte
    /// for a code's, lengths included.
    EmptyAfter(usize),
}

/// The packed codes cut into sub-blocks, each led by its length.
pub fn in_sub_blocks(packed: &[u8], cut: SubBlocks) -> Vec<u8> {
    let mut bytes = Vec::new();
    match cut {
        SubBlocks::Longest(longest) => {
            for block in packed.chunks(longest) {
                bytes.push(block.len() as u8);
                bytes.extend(block);
            }
            bytes.push(0);
        }
        SubBlocks::EmptyAfter(first) => {
            bytes.push(first as u8);
            bytes.extend(&packed[..first]);
            bytes.push(0);
            bytes.extend(&packed[first..]);
        }
    }
    bytes
}
