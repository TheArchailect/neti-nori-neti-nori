//! Encoding puzzle set files, in the format `decode_puzzle_set` reads.

use crate::puzzle::Puzzle;
use crate::puzzle_sets::PUZZLE_SET_FILE_SIGNATURE;

/// A puzzle set file holding `puzzles`, all of board size `size`.
pub fn encode_puzzle_set(size: usize, puzzles: &[Puzzle]) -> Vec<u8> {
    let mut bytes = PUZZLE_SET_FILE_SIGNATURE.to_vec();
    bytes.push(u8::try_from(size).expect("a board is at most 255 cells wide"));
    let puzzle_count = u16::try_from(puzzles.len()).expect("a set holds at most 65535 puzzles");
    bytes.extend(puzzle_count.to_le_bytes());
    for puzzle in puzzles {
        assert_eq!(puzzle.size, size, "a set holds puzzles of one size");
        encode_puzzle(&mut bytes, puzzle);
    }
    bytes
}

fn encode_puzzle(bytes: &mut Vec<u8>, puzzle: &Puzzle) {
    bytes.extend(puzzle.seed.to_le_bytes());
    let domino_count =
        u16::try_from(puzzle.answer.len()).expect("an answer holds at most 65535 dominoes");
    bytes.extend(domino_count.to_le_bytes());
    for cell in puzzle.answer.iter().flatten() {
        bytes.extend(
            u16::try_from(*cell)
                .expect("a board holds at most 65536 cells")
                .to_le_bytes(),
        );
    }
    for board in [&puzzle.first_board, &puzzle.final_board] {
        let regions = board
            .region_of_cell
            .iter()
            .map(|region| u8::try_from(*region).expect("a board has at most 256 regions"));
        bytes.extend(regions);
    }
}
