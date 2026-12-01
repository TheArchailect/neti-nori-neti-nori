//! A square board divided into regions.

/// The cells sharing an edge with `cell` on a board `size` cells wide.
pub fn cell_neighbours(size: usize, cell: usize) -> impl Iterator<Item = usize> + use<> {
    let (row, column) = (cell / size, cell % size);
    let up = (row > 0).then(|| cell - size);
    let down = (row + 1 < size).then(|| cell + size);
    let left = (column > 0).then(|| cell - 1);
    let right = (column + 1 < size).then(|| cell + 1);
    [up, down, left, right].into_iter().flatten()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Board {
    /// The number of cells along each side.
    pub size: usize,
    /// The region of each cell, row by row.
    pub region_of_cell: Vec<u16>,
}

impl Board {
    pub fn region_count(&self) -> usize {
        self.region_of_cell
            .iter()
            .map(|region| *region as usize + 1)
            .max()
            .unwrap_or(0)
    }

    pub fn tiles_per_region(&self, cell_has_tile: &[bool]) -> Vec<usize> {
        let mut counts = vec![0; self.region_count()];
        for (cell, region) in self.region_of_cell.iter().enumerate() {
            counts[*region as usize] += usize::from(cell_has_tile[cell]);
        }
        counts
    }

    /// Whether every tile has exactly one neighbouring tile and every region holds exactly two tiles.
    pub fn is_solved_by(&self, cell_has_tile: &[bool]) -> bool {
        let any_tile_without_exactly_one_neighbouring_tile = (0..cell_has_tile.len())
            .filter(|cell| cell_has_tile[*cell])
            .any(|cell| {
                cell_neighbours(self.size, cell)
                    .filter(|neighbour| cell_has_tile[*neighbour])
                    .count()
                    != 1
            });
        !any_tile_without_exactly_one_neighbouring_tile
            && self
                .tiles_per_region(cell_has_tile)
                .iter()
                .all(|count| *count == 2)
    }
}
