//! The puzzle rules of Neti-Nori Neti-Nori: Norinori played on boards that change with every
//! domino. `README.md` explains how the boards are drawn and why each puzzle has one answer.

mod board;
mod board_drawing;
mod dominoes;
mod puzzle;
#[cfg(feature = "puzzle_set_generation")]
mod puzzle_set_generation;
mod puzzle_sets;
mod region_colours;
mod seeded_random;
mod solution_search;

pub use board::{Board, cell_neighbours};
pub use dominoes::{
    Domino, TileStanding, dominoes_of_tiles, legal_dominoes, tile_standings, tiles_of_dominoes,
};
pub use puzzle::Puzzle;
#[cfg(feature = "puzzle_set_generation")]
pub use puzzle_set_generation::encode_puzzle_set;
pub use puzzle_sets::{decode_puzzle_set, puzzle_count_of_size, puzzle_of_size, puzzle_set_sizes};
