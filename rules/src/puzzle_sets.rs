//! The puzzle sets built into the game, one per board size, generated beforehand by
//! `generate_puzzle_sets` into `puzzle_sets/`.
//!
//! File format: the signature `NPS1`, the board size (one byte) and the puzzle count (two bytes),
//! then for each puzzle its seed (eight bytes), its answer's domino count (two bytes), each domino's
//! two cells (two bytes each), and the region of every cell of its first board, then of its final
//! board, row by row (one byte each). Numbers are little-endian.

use std::sync::OnceLock;

use crate::board::Board;
use crate::dominoes::Domino;
use crate::puzzle::Puzzle;

include!(concat!(env!("OUT_DIR"), "/built_in_puzzle_set_files.rs"));

pub(crate) const PUZZLE_SET_FILE_SIGNATURE: &[u8; 4] = b"NPS1";

/// The board sizes the sets hold, smallest first.
pub fn puzzle_set_sizes() -> Vec<usize> {
    built_in_puzzle_sets()
        .iter()
        .map(|(size, _)| *size)
        .collect()
}

/// Zero for a size without a set.
pub fn puzzle_count_of_size(size: usize) -> usize {
    puzzle_set_of_size(size).map_or(0, <[Puzzle]>::len)
}

/// The puzzle at `index` in the size's set, counting round past its end; none for a size without a
/// set.
pub fn puzzle_of_size(size: usize, index: usize) -> Option<Puzzle> {
    let set = puzzle_set_of_size(size).filter(|set| !set.is_empty())?;
    Some(set[index % set.len()].clone())
}

fn puzzle_set_of_size(size: usize) -> Option<&'static [Puzzle]> {
    let mut sets = built_in_puzzle_sets().iter();
    sets.find(|(set_size, _)| *set_size == size)
        .map(|(_, set)| set.as_slice())
}

/// The built-in puzzle set files, decoded once, smallest size first.
fn built_in_puzzle_sets() -> &'static [(usize, Vec<Puzzle>)] {
    static DECODED_PUZZLE_SETS: OnceLock<Vec<(usize, Vec<Puzzle>)>> = OnceLock::new();
    DECODED_PUZZLE_SETS.get_or_init(|| {
        let decoded = BUILT_IN_PUZZLE_SET_FILES.iter().map(|bytes| {
            decode_puzzle_set(bytes)
                .expect("the built-in puzzle sets are written by generate_puzzle_sets")
        });
        let mut sets: Vec<(usize, Vec<Puzzle>)> = decoded.collect();
        sets.sort_by_key(|(size, _)| *size);
        sets
    })
}

/// The board size and puzzles of a puzzle set file; none where the bytes are not one.
pub fn decode_puzzle_set(bytes: &[u8]) -> Option<(usize, Vec<Puzzle>)> {
    let mut reader = ByteReader { bytes, position: 0 };
    (reader.take(PUZZLE_SET_FILE_SIGNATURE.len())? == PUZZLE_SET_FILE_SIGNATURE).then_some(())?;
    let size = usize::from(reader.take(1)?[0]);
    let puzzle_count = reader.read_little_endian_number::<2>()?;
    let puzzles: Option<Vec<Puzzle>> = (0..puzzle_count)
        .map(|_| reader.read_puzzle(size))
        .collect();
    (reader.position == bytes.len()).then_some((size, puzzles?))
}

struct ByteReader<'bytes> {
    bytes: &'bytes [u8],
    position: usize,
}

impl ByteReader<'_> {
    fn take(&mut self, length: usize) -> Option<&[u8]> {
        let taken = self.bytes.get(self.position..self.position + length)?;
        self.position += length;
        Some(taken)
    }

    fn read_little_endian_number<const BYTE_COUNT: usize>(&mut self) -> Option<u64> {
        let taken = self.take(BYTE_COUNT)?;
        Some(
            taken
                .iter()
                .rev()
                .fold(0, |number, byte| (number << 8) | u64::from(*byte)),
        )
    }

    fn read_domino(&mut self) -> Option<Domino> {
        let first_cell = self.read_little_endian_number::<2>()? as usize;
        let second_cell = self.read_little_endian_number::<2>()? as usize;
        Some([first_cell, second_cell])
    }

    fn read_board(&mut self, size: usize) -> Option<Board> {
        let region_of_cell = self
            .take(size * size)?
            .iter()
            .map(|region| u16::from(*region))
            .collect();
        Some(Board {
            size,
            region_of_cell,
        })
    }

    fn read_puzzle(&mut self, size: usize) -> Option<Puzzle> {
        let seed = self.read_little_endian_number::<8>()?;
        let domino_count = self.read_little_endian_number::<2>()?;
        let answer: Option<Vec<Domino>> = (0..domino_count).map(|_| self.read_domino()).collect();
        let answer = answer?;
        let first_board = self.read_board(size)?;
        let final_board = self.read_board(size)?;
        Some(Puzzle {
            size,
            seed,
            answer,
            first_board,
            final_board,
        })
    }
}
