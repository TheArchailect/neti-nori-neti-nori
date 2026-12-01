//! Which puzzle each level plays. Levels climb one size at a time from the first board size to the
//! largest the puzzle sets hold, then a new round starts. Each run takes its own seed, so runs play
//! different puzzles, and within a run a size plays every puzzle of its set before any repeats.

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::time::{SystemTime, UNIX_EPOCH};

use neti_nori_puzzle_rules::{Puzzle, puzzle_count_of_size, puzzle_of_size, puzzle_set_sizes};

/// A seed from the system's randomness, different every run.
pub fn new_run_seed() -> u64 {
    let mut hasher = RandomState::new().build_hasher();
    let since_epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_nanos());
    hasher.write_u128(since_epoch);
    hasher.finish()
}

/// The sizes a round climbs: those the sets hold from `first_board_size`, or the largest when none
/// is that large.
fn sizes_of_a_round(first_board_size: usize) -> Vec<usize> {
    let sizes = puzzle_set_sizes();
    let climbed: Vec<usize> = sizes
        .iter()
        .copied()
        .filter(|size| *size >= first_board_size)
        .collect();
    match climbed.is_empty() {
        true => sizes.last().copied().into_iter().collect(),
        false => climbed,
    }
}

/// Where a run's puzzles of a size start in the size's set.
fn first_puzzle_index(run_seed: u64, size: usize) -> usize {
    let mixed = (run_seed ^ (size as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15))
        .wrapping_mul(0xbf58_476d_1ce4_e5b9);
    (mixed >> 32) as usize
}

pub fn puzzle_of_level(first_board_size: usize, run_seed: u64, level: usize) -> Puzzle {
    let sizes = sizes_of_a_round(first_board_size);
    let size = *sizes
        .get(level % sizes.len().max(1))
        .expect("the game is built with its puzzle sets");
    let round = level / sizes.len();
    let index =
        first_puzzle_index(run_seed, size).wrapping_add(round) % puzzle_count_of_size(size).max(1);
    puzzle_of_size(size, index).expect("a round climbs only sizes the puzzle sets hold")
}
