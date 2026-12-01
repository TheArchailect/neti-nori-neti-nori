//! Moving a cell across a region border, keeping both regions in one piece.

use crate::board::{Board, cell_neighbours};
use crate::seeded_random::SeededRandom;

/// Random cells tried for a border move before giving up.
const CELLS_TRIED_PER_MOVE: usize = 64;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct BorderMove {
    pub(crate) cell: usize,
    #[cfg(feature = "puzzle_set_generation")]
    pub(crate) from_region: u16,
    pub(crate) to_region: u16,
}

/// Whether `cell`'s region stays in one piece without it. False when `cell` is its region's only cell.
fn region_stays_connected_without(board: &Board, cell: usize) -> bool {
    let region = board.region_of_cell[cell];
    let other_cells: Vec<usize> = (0..board.region_of_cell.len())
        .filter(|other| board.region_of_cell[*other] == region && *other != cell)
        .collect();
    let Some(start) = other_cells.first().copied() else {
        return false;
    };
    let mut to_visit = vec![start];
    let mut reached = vec![false; board.region_of_cell.len()];
    reached[start] = true;
    while let Some(visiting) = to_visit.pop() {
        for neighbour in cell_neighbours(board.size, visiting) {
            if neighbour != cell && board.region_of_cell[neighbour] == region && !reached[neighbour]
            {
                reached[neighbour] = true;
                to_visit.push(neighbour);
            }
        }
    }
    other_cells.iter().all(|other| reached[*other])
}

/// The moves of `cell` into each neighbouring region; none when its own region would split.
pub(crate) fn border_moves_of_cell(board: &Board, cell: usize) -> Vec<BorderMove> {
    let from_region = board.region_of_cell[cell];
    let mut neighbouring_regions: Vec<u16> = cell_neighbours(board.size, cell)
        .map(|neighbour| board.region_of_cell[neighbour])
        .filter(|region| *region != from_region)
        .collect();
    neighbouring_regions.sort_unstable();
    neighbouring_regions.dedup();
    if neighbouring_regions.is_empty() || !region_stays_connected_without(board, cell) {
        return Vec::new();
    }
    let border_move = |to_region| BorderMove {
        cell,
        #[cfg(feature = "puzzle_set_generation")]
        from_region,
        to_region,
    };
    neighbouring_regions.into_iter().map(border_move).collect()
}

/// Moves a random cell without an answer tile into a neighbouring region. None when no move was
/// found.
pub(crate) fn move_random_border_cell(
    board: &mut Board,
    answer_tiles: &[bool],
    random: &mut SeededRandom,
) -> Option<BorderMove> {
    let chosen = (0..CELLS_TRIED_PER_MOVE).find_map(|_| {
        let cell = random.index_below(board.region_of_cell.len());
        if answer_tiles[cell] {
            return None;
        }
        let moves = border_moves_of_cell(board, cell);
        moves.get(random.index_below(moves.len())).copied()
    })?;
    board.region_of_cell[chosen.cell] = chosen.to_region;
    Some(chosen)
}
