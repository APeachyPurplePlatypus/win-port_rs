//! The routines that fill the game's tables from the lines of its loaded text file give
//! the same results as the original ones.
//!
//! The original routines read numbers through the 1995 runtime library; the oracle links
//! stand-ins for it, as the comparisons of the text reader's routines say.

use colonization_rules::game::Game;
use colonization_rules::game_data::load_terrain;
use colonization_rules::heap::Heap;
use colonization_rules::terrain::{TerrainFacts, TERRAIN_FACTS_COUNT, TERRAIN_FACTS_RECORD_BYTES};
use original_check::{assert_matches_original, pattern_byte};

/// The sizes of the loaded text and of the pool's block the oracle's runner reads.
const LOADED_TEXT_BYTES: usize = 128;
const POOL_BLOCK_BYTES: usize = 128;
const TERRAIN_FACTS_PATTERN_SALT: usize = 293;

/// A game whose terrain facts hold their pattern, whose pool has a block that is not
/// locked yet with `used` bytes handed out, and whose loaded text is `line` and a newline
/// followed by bytes that are no part of it.
fn game_about_to_read(line: &[u8], used: u16, text_count: i16) -> Game {
    let mut game = Game::blank();
    for (kind, facts) in game.terrain_facts.iter_mut().enumerate() {
        *facts = TerrainFacts(std::array::from_fn(|offset| {
            pattern_byte(
                kind * TERRAIN_FACTS_RECORD_BYTES + offset,
                TERRAIN_FACTS_PATTERN_SALT,
            )
        }));
    }
    let block = (0..POOL_BLOCK_BYTES)
        .map(|position| pattern_byte(position, line.len()) | 0x80)
        .collect();
    game.text_pool.heap = Heap::locked_over(block);
    game.text_pool.heap.is_locked = false;
    game.text_pool.heap.used = used;
    game.text_pool.heap.avail = POOL_BLOCK_BYTES as u16 - used;
    game.text_pool.count = text_count;

    let mut loaded_text = vec![b'~'; LOADED_TEXT_BYTES];
    loaded_text[..line.len()].copy_from_slice(line);
    loaded_text[line.len()] = b'\n';
    game.text_reader.loaded_text = loaded_text;
    game
}

/// A full line, one with numbers in each base and blanks to tidy, one whose numbers do
/// not fit a byte or are negative, one with too few fields and an empty one; read into the
/// first kind of terrain, one in the middle and the last, with the name stored at the
/// start of the pool's block and further in.
///
/// Left out: a kind of terrain outside the table, which the port refuses.
#[test]
fn load_terrain_matches_the_original() {
    const LINES: [&[u8]; 5] = [
        b"Tundra,1,2,3,4,5,6,7,8,9,10,11,12,13",
        b" Mixed_Forest , 0x1f,0b101, 0d9 ,7, 0,1,2,3,4,5,6,7,8, 99",
        b"Hills,256,300,-1,-128,255,0x1ff,1000,32767,-32768,65535,65536,1,2",
        b"Ocean,4,2",
        b"",
    ];
    const ROWS: [i16; 3] = [0, 14, TERRAIN_FACTS_COUNT as i16 - 1];
    const POOL_STATES: [(u16, i16); 2] = [(0, 0), (20, 7)];

    let mut oracle_input = Vec::new();
    let mut ported_results = Vec::new();
    for line in LINES {
        for row in ROWS {
            for (used, text_count) in POOL_STATES {
                let mut game = game_about_to_read(line, used, text_count);
                oracle_input.extend(&game.text_reader.loaded_text);
                oracle_input.extend(game.text_pool.heap.memory.as_ref().expect("a block"));
                oracle_input.extend(used.to_le_bytes());
                oracle_input.extend(text_count.to_le_bytes());
                oracle_input.extend(row.to_le_bytes());

                load_terrain(&mut game, row);

                for facts in &game.terrain_facts {
                    ported_results.extend(facts.0);
                }
                ported_results.extend(game.text_pool.heap.memory.as_ref().expect("a block"));
                ported_results.extend(game.text_pool.heap.used.to_le_bytes());
                ported_results.extend(game.text_pool.count.to_le_bytes());
                let reader = &game.text_reader;
                ported_results.extend((reader.read_position as i16).to_le_bytes());
                ported_results.extend((reader.line_cursor as i16).to_le_bytes());
                ported_results.extend(reader.line);
                ported_results.extend(reader.field);
            }
        }
    }
    assert_matches_original("load_terrain", &oracle_input, &ported_results);
}

#[test]
#[should_panic(expected = "load_terrain")]
fn load_terrain_refuses_a_kind_of_terrain_outside_the_table() {
    let mut game = game_about_to_read(b"Nowhere,1", 0, 0);
    load_terrain(&mut game, TERRAIN_FACTS_COUNT as i16);
}
