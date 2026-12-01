//! The wrong solutions found while a board is reshaped toward a unique solution. Each is
//! remembered, so that a border move ruling one out does not let another back in.

use crate::board::Board;
use crate::board_drawing::BorderMove;

/// A solution of an earlier shape of the board, and how it stands on the board now.
struct WrongSolution {
    cell_has_tile: Vec<bool>,
    tiles_per_region: Vec<usize>,
    /// It solves the board again when this is zero.
    regions_without_two_tiles: usize,
}

impl WrongSolution {
    fn on_board(board: &Board, cell_has_tile: Vec<bool>) -> Self {
        let tiles_per_region = board.tiles_per_region(&cell_has_tile);
        let regions_without_two_tiles =
            tiles_per_region.iter().filter(|count| **count != 2).count();
        Self {
            cell_has_tile,
            tiles_per_region,
            regions_without_two_tiles,
        }
    }

    fn regions_without_two_tiles_after(&self, border_move: BorderMove) -> usize {
        if !self.cell_has_tile[border_move.cell] {
            return self.regions_without_two_tiles;
        }
        let losing = self.tiles_per_region[border_move.from_region as usize];
        let gaining = self.tiles_per_region[border_move.to_region as usize];
        let without_two = |count: usize| usize::from(count != 2);
        self.regions_without_two_tiles + without_two(losing - 1) + without_two(gaining + 1)
            - without_two(losing)
            - without_two(gaining)
    }

    fn apply_border_move(&mut self, border_move: BorderMove) {
        self.regions_without_two_tiles = self.regions_without_two_tiles_after(border_move);
        if self.cell_has_tile[border_move.cell] {
            self.tiles_per_region[border_move.from_region as usize] -= 1;
            self.tiles_per_region[border_move.to_region as usize] += 1;
        }
    }
}

#[derive(Default)]
pub(super) struct KnownWrongSolutions {
    known: Vec<WrongSolution>,
}

impl KnownWrongSolutions {
    /// Remembers a solution of `board`, once.
    pub(super) fn remember(&mut self, board: &Board, cell_has_tile: Vec<bool>) {
        if self
            .known
            .iter()
            .all(|wrong| wrong.cell_has_tile != cell_has_tile)
        {
            self.known
                .push(WrongSolution::on_board(board, cell_has_tile));
        }
    }

    /// Those that solve the board as it is now.
    pub(super) fn solving_now(&self) -> Vec<&[bool]> {
        let solving = self
            .known
            .iter()
            .filter(|wrong| wrong.regions_without_two_tiles == 0);
        solving.map(|wrong| &*wrong.cell_has_tile).collect()
    }

    pub(super) fn count_solving_after(&self, border_move: BorderMove) -> usize {
        self.known
            .iter()
            .filter(|wrong| wrong.regions_without_two_tiles_after(border_move) == 0)
            .count()
    }

    pub(super) fn apply_border_move(&mut self, border_move: BorderMove) {
        self.known
            .iter_mut()
            .for_each(|wrong| wrong.apply_border_move(border_move));
    }
}
