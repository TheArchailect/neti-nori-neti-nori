//! Whether a puzzle's boards together leave only its answer, found by what the rules force alone,
//! without ever trying a cell, so a player can reason it out.

use crate::board::cell_neighbours;
use crate::dominoes::Domino;
use crate::puzzle::{Puzzle, domino_set_seed};
use crate::seeded_random::SeededRandom;
use crate::solution_search::CellKnowledge;

/// Every domino the board has room for, in a seeded order.
fn dominoes_in_seeded_order(puzzle: &Puzzle) -> Vec<Domino> {
    let size = puzzle.size;
    let dominoes_from = |cell: usize| {
        cell_neighbours(size, cell)
            .filter(move |neighbour| *neighbour > cell)
            .map(move |neighbour| [cell, neighbour])
    };
    let mut dominoes: Vec<Domino> = (0..size * size).flat_map(dominoes_from).collect();
    SeededRandom::new(domino_set_seed(puzzle.seed, &puzzle.answer)).shuffle(&mut dominoes);
    dominoes
}

/// Whether the first board and the boards of one domino force every cell to the answer. Boards
/// are added only until every cell is known: another board could only rule more out.
pub(super) fn clues_leave_only_the_answer(puzzle: &Puzzle) -> bool {
    let mut knowledge = CellKnowledge::new(puzzle.size);
    let mut solutions_remain = knowledge.add_board(&puzzle.first_board);
    for domino in dominoes_in_seeded_order(puzzle) {
        if !solutions_remain || knowledge.known_tiles().is_some() {
            break;
        }
        solutions_remain = knowledge.add_board(&puzzle.board_for_domino_set(&[domino]));
    }
    solutions_remain
        && knowledge
            .known_tiles()
            .is_some_and(|tiles| tiles == puzzle.answer_tiles())
}
