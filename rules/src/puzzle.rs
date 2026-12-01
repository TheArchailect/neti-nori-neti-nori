//! A puzzle: its answer, and the board each set of dominoes gets.

use crate::board::Board;
use crate::board_drawing::{board_true_to_answer, move_random_border_cell};
use crate::dominoes::{Domino, legal_dominoes, tiles_of_dominoes};
use crate::seeded_random::SeededRandom;
use crate::solution_search::has_more_than_one_solution;

/// Drawings of a board that are refused for having only one solution; later drawings may have one.
const DRAWINGS_BEFORE_ONE_SOLUTION_IS_ALLOWED: usize = 64;
/// Drawings of a board tried before the final board stands in for it.
const BOARD_DRAWINGS_TRIED: usize = 4 * DRAWINGS_BEFORE_ONE_SOLUTION_IS_ALLOWED;
const BORDER_MOVES_PER_CELL: usize = 4;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Puzzle {
    pub size: usize,
    /// Fixes the board of every domino set.
    pub seed: u64,
    pub answer: Vec<Domino>,
    /// The board before any domino: each of its two-cell regions shows a domino of the answer.
    pub first_board: Board,
    /// The board of the answer: an ordinary Norinori board whose only solution is the answer.
    pub final_board: Board,
}

/// The seed of the board of `dominoes` in the puzzle of `puzzle_seed`.
pub(crate) fn domino_set_seed(puzzle_seed: u64, dominoes: &[Domino]) -> u64 {
    let cells = dominoes.iter().flatten();
    cells.fold(puzzle_seed ^ 0xcbf2_9ce4_8422_2325, |hash, cell| {
        (hash ^ (*cell as u64 + 1)).wrapping_mul(0x0100_0000_01b3)
    })
}

impl Puzzle {
    pub fn answer_tiles(&self) -> Vec<bool> {
        tiles_of_dominoes(self.size, &self.answer)
    }

    /// The domino sets that placing or lifting one tile leads to, the fullest first. A player never
    /// holds more tiles than the answer has.
    pub fn next_domino_sets(
        &self,
        cell_has_tile: &[bool],
        current_domino_set: &[Domino],
    ) -> Vec<Vec<Domino>> {
        let placed_tile_count = cell_has_tile.iter().filter(|has_tile| **has_tile).count();
        let changeable_cells = (0..cell_has_tile.len())
            .filter(|cell| cell_has_tile[*cell] || placed_tile_count < 2 * self.answer.len());
        let dominoes_after_change = |cell: usize| {
            let mut changed = cell_has_tile.to_vec();
            changed[cell] = !changed[cell];
            legal_dominoes(self.size, &changed)
        };
        let mut sets: Vec<Vec<Domino>> = changeable_cells
            .filter_map(dominoes_after_change)
            .filter(|set| set != current_domino_set)
            .collect();
        sets.sort_unstable_by(|first, second| {
            second.len().cmp(&first.len()).then(first.cmp(second))
        });
        sets.dedup();
        sets
    }

    fn is_answer(&self, dominoes: &[Domino]) -> bool {
        dominoes.len() == self.answer.len()
            && dominoes.iter().all(|domino| self.answer.contains(domino))
    }

    /// The first board for no dominoes and the final board for the answer. Any other set of
    /// dominoes gets a board true to the answer that its own tiles do not solve, with more than one
    /// solution where one is found; the final board stands in when no drawing qualifies.
    pub fn board_for_domino_set(&self, dominoes: &[Domino]) -> Board {
        if self.is_answer(dominoes) {
            return self.final_board.clone();
        }
        if dominoes.is_empty() {
            return self.first_board.clone();
        }
        let domino_tiles = tiles_of_dominoes(self.size, dominoes);
        let answer_tiles = self.answer_tiles();
        let mut random = SeededRandom::new(domino_set_seed(self.seed, dominoes));
        let border_moves_per_drawing = self.size * self.size * BORDER_MOVES_PER_CELL;
        for drawing in 0..BOARD_DRAWINGS_TRIED {
            let Some(mut board) = board_true_to_answer(self.size, &self.answer, &[], &mut random)
            else {
                continue;
            };
            for _ in 0..random.index_below(self.size) {
                move_random_border_cell(&mut board, &answer_tiles, &mut random);
            }
            for _ in 0..border_moves_per_drawing {
                let refuses_domino_tiles = !board.is_solved_by(&domino_tiles);
                let solution_count_acceptable = || {
                    drawing >= DRAWINGS_BEFORE_ONE_SOLUTION_IS_ALLOWED
                        || has_more_than_one_solution(&board)
                };
                if refuses_domino_tiles && solution_count_acceptable() {
                    return board;
                }
                move_random_border_cell(&mut board, &answer_tiles, &mut random);
            }
        }
        self.final_board.clone()
    }

    /// Each region's colour on `board`, the board of `dominoes`, out of `palette_size` colours.
    pub fn region_colours(
        &self,
        board: &Board,
        dominoes: &[Domino],
        palette_size: usize,
    ) -> Vec<usize> {
        board.region_colours(palette_size, domino_set_seed(self.seed, dominoes))
    }
}
