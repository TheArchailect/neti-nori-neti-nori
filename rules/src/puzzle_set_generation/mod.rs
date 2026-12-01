//! Generating puzzles and writing them into puzzle sets. Compiled only with the
//! `puzzle_set_generation` feature: the game plays the built-in sets.

mod clue_sufficiency;
mod known_wrong_solutions;
mod puzzle_set_encoding;
mod unique_solution_board;

pub use puzzle_set_encoding::encode_puzzle_set;

use crate::board::Board;
use crate::board_drawing::board_true_to_answer;
use crate::dominoes::{Domino, dominoes_of_tiles};
use crate::puzzle::{Puzzle, domino_set_seed};
use crate::seeded_random::SeededRandom;
use crate::solution_search::has_more_than_one_solution;
use clue_sufficiency::clues_leave_only_the_answer;
use unique_solution_board::generate_unique_solution_board;

/// First boards drawn for one answer before trying another answer.
const FIRST_BOARD_DRAWINGS: usize = 64;
/// How far apart, in seeds, the answers tried for one puzzle are.
const ANSWER_SEED_STEP: u64 = 0x0000_0100_0000_01b3;

/// One two-cell region per four dominoes, and always at least one.
fn two_cell_region_count(answer_domino_count: usize) -> usize {
    (answer_domino_count / 4).max(1)
}

/// A board true to the answer, with two-cell regions to start from and more than one solution.
/// None when no drawing qualified for this answer.
fn first_board(size: usize, seed: u64, answer: &[Domino]) -> Option<Board> {
    let mut random = SeededRandom::new(domino_set_seed(seed, &[]));
    (0..FIRST_BOARD_DRAWINGS).find_map(|_| {
        let mut dominoes = answer.to_vec();
        random.shuffle(&mut dominoes);
        let dominoes_with_own_region = &dominoes[..two_cell_region_count(answer.len())];
        let board = board_true_to_answer(size, answer, dominoes_with_own_region, &mut random)?;
        has_more_than_one_solution(&board).then_some(board)
    })
}

impl Puzzle {
    /// The puzzle of `size` and `seed`: the first answer tried whose final board has only that
    /// answer as its solution, that has a first board, and whose boards' clues leave only the answer.
    pub fn generate(size: usize, seed: u64) -> Self {
        let try_answer = |attempt: u64| {
            let answer_seed = seed.wrapping_add(attempt.wrapping_mul(ANSWER_SEED_STEP));
            let (final_board, answer_tiles) = generate_unique_solution_board(size, answer_seed);
            let answer = dominoes_of_tiles(size, &answer_tiles);
            let first_board = first_board(size, seed, &answer)?;
            let puzzle = Self {
                size,
                seed,
                answer,
                first_board,
                final_board,
            };
            clues_leave_only_the_answer(&puzzle).then_some(puzzle)
        };
        (0..).find_map(try_answer).expect("answers never run out")
    }
}
