//! Searching a board's solutions. The regions of several boards can be held at once, and a
//! solution then solves all of them.
//!
//! Every cell the rules leave one choice for is set first; a cell is only tried both ways where
//! nothing is forced, so a search that ends by itself has found every solution.

use crate::board::{Board, cell_neighbours};
use crate::seeded_random::SeededRandom;

#[derive(Clone, Copy, PartialEq, Eq)]
enum CellContent {
    Unknown,
    Empty,
    Tile,
}

struct RegionKnowledge {
    cells: Vec<usize>,
    tile_count: usize,
    unknown_cell_count: usize,
}

/// What is known of every cell, given the boards held.
pub(crate) struct CellKnowledge {
    neighbours_of_cell: Vec<Vec<usize>>,
    content_of_cell: Vec<CellContent>,
    regions: Vec<RegionKnowledge>,
    /// The regions each cell belongs to, one of each board.
    regions_of_cell: Vec<Vec<usize>>,
    /// So they can be taken back.
    cells_set_in_order: Vec<usize>,
    /// Cells set whose consequences are still to be followed.
    cells_to_follow: Vec<usize>,
}

impl CellKnowledge {
    pub(crate) fn new(size: usize) -> Self {
        let cell_count = size * size;
        Self {
            neighbours_of_cell: (0..cell_count)
                .map(|cell| cell_neighbours(size, cell).collect())
                .collect(),
            content_of_cell: vec![CellContent::Unknown; cell_count],
            regions: Vec::new(),
            regions_of_cell: vec![Vec::new(); cell_count],
            cells_set_in_order: Vec::new(),
            cells_to_follow: Vec::new(),
        }
    }

    /// Holds a board's regions too, and sets what they force. False when no solution is left.
    pub(crate) fn add_board(&mut self, board: &Board) -> bool {
        let first_new_region = self.regions.len();
        let empty_region = || RegionKnowledge {
            cells: Vec::new(),
            tile_count: 0,
            unknown_cell_count: 0,
        };
        self.regions
            .extend((0..board.region_count()).map(|_| empty_region()));
        for (cell, board_region) in board.region_of_cell.iter().enumerate() {
            let region_index = first_new_region + *board_region as usize;
            self.regions_of_cell[cell].push(region_index);
            let region = &mut self.regions[region_index];
            region.cells.push(cell);
            region.tile_count += usize::from(self.content_of_cell[cell] == CellContent::Tile);
            region.unknown_cell_count +=
                usize::from(self.content_of_cell[cell] == CellContent::Unknown);
        }
        (first_new_region..self.regions.len()).all(|region| self.force_region(region))
            && self.force_consequences()
    }

    /// Which cells hold a tile, once every cell's content is known.
    pub(crate) fn known_tiles(&self) -> Option<Vec<bool>> {
        let all_known = !self.content_of_cell.contains(&CellContent::Unknown);
        all_known.then(|| {
            self.content_of_cell
                .iter()
                .map(|content| *content == CellContent::Tile)
                .collect()
        })
    }

    fn set_cell(&mut self, cell: usize, content: CellContent) -> bool {
        if self.content_of_cell[cell] != CellContent::Unknown {
            return self.content_of_cell[cell] == content;
        }
        self.content_of_cell[cell] = content;
        self.cells_set_in_order.push(cell);
        self.cells_to_follow.push(cell);
        for region in &self.regions_of_cell[cell] {
            let region = &mut self.regions[*region];
            region.unknown_cell_count -= 1;
            region.tile_count += usize::from(content == CellContent::Tile);
        }
        true
    }

    fn take_back_to(&mut self, kept: usize) {
        self.cells_to_follow.clear();
        for cell in self.cells_set_in_order.drain(kept..) {
            for region in &self.regions_of_cell[cell] {
                let region = &mut self.regions[*region];
                region.unknown_cell_count += 1;
                region.tile_count -= usize::from(self.content_of_cell[cell] == CellContent::Tile);
            }
            self.content_of_cell[cell] = CellContent::Unknown;
        }
    }

    /// Sets every cell the rules leave one choice for. False when they leave none somewhere.
    fn force_consequences(&mut self) -> bool {
        while let Some(cell) = self.cells_to_follow.pop() {
            let regions_hold = (0..self.regions_of_cell[cell].len())
                .all(|index| self.force_region(self.regions_of_cell[cell][index]));
            let neighbours_hold = (0..self.neighbours_of_cell[cell].len())
                .all(|index| self.force_cell(self.neighbours_of_cell[cell][index]));
            if !regions_hold || !neighbours_hold || !self.force_cell(cell) {
                return false;
            }
        }
        true
    }

    /// A region holding its two tiles has no more, and one with only two cells left for them holds
    /// tiles on both.
    fn force_region(&mut self, index: usize) -> bool {
        let RegionKnowledge {
            tile_count,
            unknown_cell_count,
            ..
        } = self.regions[index];
        if tile_count > 2 || tile_count + unknown_cell_count < 2 {
            return false;
        }
        match (tile_count == 2, tile_count + unknown_cell_count == 2) {
            (true, _) => self.set_unknown_cells_of_region(index, CellContent::Empty),
            (_, true) => self.set_unknown_cells_of_region(index, CellContent::Tile),
            _ => true,
        }
    }

    fn set_unknown_cells_of_region(&mut self, index: usize, content: CellContent) -> bool {
        (0..self.regions[index].cells.len()).all(|position| {
            let cell = self.regions[index].cells[position];
            self.content_of_cell[cell] != CellContent::Unknown || self.set_cell(cell, content)
        })
    }

    /// A tile has exactly one neighbouring tile; a cell neighbouring two tiles, or with no possible
    /// partner, is empty.
    fn force_cell(&mut self, cell: usize) -> bool {
        let neighbours_with = |content: CellContent| {
            self.neighbours_of_cell[cell]
                .iter()
                .filter(|neighbour| self.content_of_cell[**neighbour] == content)
                .count()
        };
        let (tiles, unknown) = (
            neighbours_with(CellContent::Tile),
            neighbours_with(CellContent::Unknown),
        );
        match (self.content_of_cell[cell], tiles, unknown) {
            (CellContent::Tile, 2.., _) | (CellContent::Tile, 0, 0) => false,
            (CellContent::Tile, 1, _) => self.set_unknown_neighbours(cell, CellContent::Empty),
            (CellContent::Tile, 0, 1) => self.set_unknown_neighbours(cell, CellContent::Tile),
            (CellContent::Unknown, 2.., _) | (CellContent::Unknown, 0, 0) => {
                self.set_cell(cell, CellContent::Empty)
            }
            _ => true,
        }
    }

    fn set_unknown_neighbours(&mut self, cell: usize, content: CellContent) -> bool {
        (0..self.neighbours_of_cell[cell].len()).all(|position| {
            let neighbour = self.neighbours_of_cell[cell][position];
            self.content_of_cell[neighbour] != CellContent::Unknown
                || self.set_cell(neighbour, content)
        })
    }
}

#[derive(Clone, Copy)]
pub(crate) struct SearchLimits {
    pub(crate) solutions_wanted: usize,
    /// Cells tried before the search stops: counted, never timed, so every machine stops alike.
    pub(crate) steps_left: usize,
}

pub(crate) struct SearchOutcome {
    pub(crate) solutions: Vec<Vec<bool>>,
    /// Whether the search ended by itself, so that there are no other solutions.
    #[cfg(feature = "puzzle_set_generation")]
    pub(crate) searched_everything: bool,
}

struct Search {
    knowledge: CellKnowledge,
    limits: SearchLimits,
    random_trial_order: Option<SeededRandom>,
    solutions: Vec<Vec<bool>>,
}

impl Search {
    /// An unknown cell of the region with the fewest unknown cells.
    fn cell_to_try(&mut self) -> Option<usize> {
        let open_regions = self
            .knowledge
            .regions
            .iter()
            .filter(|region| region.unknown_cell_count > 0);
        let region = open_regions.min_by_key(|region| region.unknown_cell_count)?;
        let skipped = self
            .random_trial_order
            .as_mut()
            .map_or(0, |order| order.index_below(region.unknown_cell_count));
        let mut unknown_cells_of_region = region
            .cells
            .iter()
            .copied()
            .filter(|cell| self.knowledge.content_of_cell[*cell] == CellContent::Unknown);
        unknown_cells_of_region.nth(skipped)
    }

    fn search(&mut self) {
        if self.solutions.len() >= self.limits.solutions_wanted || self.limits.steps_left == 0 {
            return;
        }
        self.limits.steps_left -= 1;
        let Some(cell) = self.cell_to_try() else {
            self.solutions.extend(self.knowledge.known_tiles());
            return;
        };
        let mut contents = [CellContent::Tile, CellContent::Empty];
        if let Some(order) = &mut self.random_trial_order {
            order.shuffle(&mut contents);
        }
        for content in contents {
            let kept = self.knowledge.cells_set_in_order.len();
            if self.knowledge.set_cell(cell, content) && self.knowledge.force_consequences() {
                self.search();
            }
            self.knowledge.take_back_to(kept);
        }
    }
}

/// The solutions of a board, trying cells and their contents in a random order where one is given.
pub(crate) fn solutions_of(
    board: &Board,
    limits: SearchLimits,
    random_trial_order: Option<SeededRandom>,
) -> SearchOutcome {
    let knowledge = CellKnowledge::new(board.size);
    let mut search = Search {
        knowledge,
        limits,
        random_trial_order,
        solutions: Vec::new(),
    };
    if search.knowledge.add_board(board) {
        search.search();
    }
    SearchOutcome {
        #[cfg(feature = "puzzle_set_generation")]
        searched_everything: search.solutions.len() < limits.solutions_wanted
            && search.limits.steps_left > 0,
        solutions: search.solutions,
    }
}

/// Whether a board is seen to have more than one solution within a fixed number of steps.
pub(crate) fn has_more_than_one_solution(board: &Board) -> bool {
    const SEARCH_STEPS: usize = 3000;
    let limits = SearchLimits {
        solutions_wanted: 2,
        steps_left: SEARCH_STEPS,
    };
    solutions_of(board, limits, None).solutions.len() == 2
}
