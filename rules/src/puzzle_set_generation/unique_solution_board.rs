//! A board with exactly one solution, which becomes a puzzle's final board. Its regions grow around
//! random dominoes, then its borders move, never across an answer tile, until every wrong solution
//! found is ruled out. It is kept only when a complete search finds the answer and nothing else.

use super::known_wrong_solutions::KnownWrongSolutions;
use crate::board::{Board, cell_neighbours};
use crate::board_drawing::{BorderMove, border_moves_of_cell, move_random_border_cell};
use crate::dominoes::{Domino, tiles_of_dominoes};
use crate::seeded_random::SeededRandom;
use crate::solution_search::{SearchLimits, solutions_of};

/// Short searches of one shape of the board, each in a random order of its own, before one long
/// search.
const SHORT_SEARCHES: usize = 4;
const SHORT_SEARCH_STEPS: usize = 4_000;
/// A board neither proven nor refuted within this many steps is given up with its answer.
const LONG_SEARCH_STEPS: usize = 300_000;
const BORDER_MOVES_PER_SHAPE: usize = 300;
const RANDOM_BORDER_MOVES_WHEN_STUCK: usize = 4;
/// Recent moves that are not undone straight away.
const RECENT_MOVES_NOT_UNDONE: usize = 12;

/// Random dominoes with no neighbouring tiles between them, packed until no more fit.
fn random_non_touching_dominoes(size: usize, random: &mut SeededRandom) -> Vec<Domino> {
    let mut shuffled_cells: Vec<usize> = (0..size * size).collect();
    random.shuffle(&mut shuffled_cells);
    let mut blocked = vec![false; size * size];
    let mut dominoes = Vec::new();
    for cell in shuffled_cells {
        let mut partners: Vec<usize> = cell_neighbours(size, cell).collect();
        random.shuffle(&mut partners);
        let Some(partner) = partners
            .into_iter()
            .find(|partner| !blocked[cell] && !blocked[*partner])
        else {
            continue;
        };
        for domino_cell in [cell, partner] {
            blocked[domino_cell] = true;
            cell_neighbours(size, domino_cell).for_each(|neighbour| blocked[neighbour] = true);
        }
        dominoes.push([cell, partner]);
    }
    dominoes
}

/// Regions grown at random from each domino until they cover the board.
fn grow_regions_from_dominoes(
    size: usize,
    dominoes: &[Domino],
    random: &mut SeededRandom,
) -> Board {
    const UNCLAIMED: u16 = u16::MAX;
    let mut board = Board {
        size,
        region_of_cell: vec![UNCLAIMED; size * size],
    };
    for (region, domino) in dominoes.iter().enumerate() {
        domino
            .iter()
            .for_each(|cell| board.region_of_cell[*cell] = region as u16);
    }
    loop {
        let mut unclaimed: Vec<usize> = (0..size * size)
            .filter(|cell| board.region_of_cell[*cell] == UNCLAIMED)
            .collect();
        if unclaimed.is_empty() {
            return board;
        }
        random.shuffle(&mut unclaimed);
        for cell in unclaimed {
            let mut neighbouring_regions: Vec<u16> = cell_neighbours(size, cell)
                .map(|neighbour| board.region_of_cell[neighbour])
                .filter(|region| *region != UNCLAIMED)
                .collect();
            if !neighbouring_regions.is_empty() {
                random.shuffle(&mut neighbouring_regions);
                board.region_of_cell[cell] = neighbouring_regions[0];
            }
        }
    }
}

enum Uniqueness {
    OnlyTheAnswer,
    OtherSolutionsFound,
    Undecided,
}

/// A board whose borders move until its answer is its only solution.
struct UniqueSolutionReshaping {
    board: Board,
    answer_tiles: Vec<bool>,
    known_wrong_solutions: KnownWrongSolutions,
    random: SeededRandom,
}

impl UniqueSolutionReshaping {
    fn search(&mut self, steps: usize, random_trial_order: Option<SeededRandom>) -> Uniqueness {
        let limits = SearchLimits {
            solutions_wanted: 2,
            steps_left: steps,
        };
        let outcome = solutions_of(&self.board, limits, random_trial_order);
        let wrong: Vec<Vec<bool>> = outcome
            .solutions
            .into_iter()
            .filter(|solution| *solution != self.answer_tiles)
            .collect();
        let wrong_found = !wrong.is_empty();
        wrong
            .into_iter()
            .for_each(|solution| self.known_wrong_solutions.remember(&self.board, solution));
        match (wrong_found, outcome.searched_everything) {
            (true, _) => Uniqueness::OtherSolutionsFound,
            (false, true) => Uniqueness::OnlyTheAnswer,
            (false, false) => Uniqueness::Undecided,
        }
    }

    fn uniqueness(&mut self) -> Uniqueness {
        let mut other_solutions_found = false;
        for _ in 0..SHORT_SEARCHES {
            let random_trial_order = SeededRandom::new(self.random.next_number());
            match self.search(SHORT_SEARCH_STEPS, Some(random_trial_order)) {
                Uniqueness::OnlyTheAnswer => return Uniqueness::OnlyTheAnswer,
                Uniqueness::OtherSolutionsFound => other_solutions_found = true,
                Uniqueness::Undecided => {}
            }
        }
        match other_solutions_found {
            true => Uniqueness::OtherSolutionsFound,
            false => self.search(LONG_SEARCH_STEPS, None),
        }
    }

    /// The move of a cell of `wrong_solution` that leaves the fewest wrong solutions, undoing none
    /// of `recent_moves`.
    fn best_move(
        &mut self,
        wrong_solution: &[bool],
        recent_moves: &[BorderMove],
    ) -> Option<BorderMove> {
        let movable_cells = (0..wrong_solution.len())
            .filter(|cell| wrong_solution[*cell] && !self.answer_tiles[*cell]);
        let mut moves: Vec<BorderMove> = movable_cells
            .flat_map(|cell| border_moves_of_cell(&self.board, cell))
            .collect();
        moves.retain(|candidate| {
            !recent_moves.iter().any(|recent| {
                recent.cell == candidate.cell && recent.from_region == candidate.to_region
            })
        });
        self.random.shuffle(&mut moves);
        moves
            .into_iter()
            .min_by_key(|candidate| self.known_wrong_solutions.count_solving_after(*candidate))
    }

    fn make_random_border_move(&mut self) {
        if let Some(border_move) =
            move_random_border_cell(&mut self.board, &self.answer_tiles, &mut self.random)
        {
            self.known_wrong_solutions.apply_border_move(border_move);
        }
    }

    /// Moves borders until no known wrong solution solves the board.
    fn rule_out_known_wrong_solutions(&mut self) {
        let mut recent_moves: Vec<BorderMove> = Vec::new();
        for _ in 0..BORDER_MOVES_PER_SHAPE {
            let solving = self.known_wrong_solutions.solving_now();
            if solving.is_empty() {
                return;
            }
            let wrong_solution = solving[self.random.index_below(solving.len())].to_vec();
            let Some(border_move) = self.best_move(&wrong_solution, &recent_moves) else {
                self.make_random_border_move();
                continue;
            };
            self.board.region_of_cell[border_move.cell] = border_move.to_region;
            self.known_wrong_solutions.apply_border_move(border_move);
            recent_moves.push(border_move);
            recent_moves.drain(..recent_moves.len().saturating_sub(RECENT_MOVES_NOT_UNDONE));
        }
        (0..RANDOM_BORDER_MOVES_WHEN_STUCK).for_each(|_| self.make_random_border_move());
    }

    /// The board once its answer is its only solution, trying no more than `shapes` shapes.
    fn reshape_until_unique(mut self, shapes: usize) -> Option<Board> {
        for _ in 0..shapes {
            match self.uniqueness() {
                Uniqueness::OnlyTheAnswer => return Some(self.board),
                Uniqueness::OtherSolutionsFound => self.rule_out_known_wrong_solutions(),
                Uniqueness::Undecided => return None,
            }
        }
        None
    }
}

/// On boards up to 5 wide the answer has as many dominoes as the board is wide, so short games
/// still have regions to read; larger boards take as many as fit.
fn required_domino_count(size: usize) -> Option<usize> {
    (size <= 5).then_some(size)
}

/// Larger boards need more reshaping before their answer is the only solution.
fn board_shapes_per_answer(size: usize) -> usize {
    size.pow(4) / 64
}

/// A board with exactly one solution, returned with that solution. The same size and seed always
/// give the same board.
pub(super) fn generate_unique_solution_board(size: usize, seed: u64) -> (Board, Vec<bool>) {
    let mut random = SeededRandom::new(seed);
    loop {
        let dominoes = random_non_touching_dominoes(size, &mut random);
        if required_domino_count(size).is_some_and(|required| dominoes.len() != required) {
            continue;
        }
        let answer_tiles = tiles_of_dominoes(size, &dominoes);
        let board = grow_regions_from_dominoes(size, &dominoes, &mut random);
        let reshaping = UniqueSolutionReshaping {
            board,
            answer_tiles: answer_tiles.clone(),
            known_wrong_solutions: KnownWrongSolutions::default(),
            random: SeededRandom::new(random.next_number()),
        };
        if let Some(board) = reshaping.reshape_until_unique(board_shapes_per_answer(size)) {
            return (board, answer_tiles);
        }
    }
}
