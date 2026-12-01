//! Territories grown across a board, one around each of a set of cells, then paired into regions.

use crate::board::cell_neighbours;
use crate::seeded_random::SeededRandom;

const UNCLAIMED: u16 = u16::MAX;
/// A cell of a two-cell region, which no territory grows into.
const RESERVED: u16 = u16::MAX - 1;

pub(super) struct TerritoryGrowth {
    size: usize,
    pub(super) territory_of_cell: Vec<u16>,
    cells_per_territory: Vec<usize>,
}

impl TerritoryGrowth {
    /// A territory around each of `centre_cells`, every other cell joining the smallest
    /// neighbouring territory. None when `reserved_cells` cut off cells no territory can reach.
    pub(super) fn around(
        size: usize,
        centre_cells: &[usize],
        reserved_cells: &[usize],
        random: &mut SeededRandom,
    ) -> Option<Self> {
        let mut growth = Self {
            size,
            territory_of_cell: vec![UNCLAIMED; size * size],
            cells_per_territory: vec![1; centre_cells.len()],
        };
        reserved_cells
            .iter()
            .for_each(|cell| growth.territory_of_cell[*cell] = RESERVED);
        for (territory, cell) in centre_cells.iter().enumerate() {
            growth.territory_of_cell[*cell] = territory as u16;
        }
        growth.grow(random);
        (!growth.territory_of_cell.contains(&UNCLAIMED)).then_some(growth)
    }

    fn grow(&mut self, random: &mut SeededRandom) {
        let size = self.size;
        loop {
            let territory_of_cell = &self.territory_of_cell;
            let frontier: Vec<usize> = (0..territory_of_cell.len())
                .filter(|cell| territory_of_cell[*cell] == UNCLAIMED)
                .filter(|cell| {
                    cell_neighbours(size, *cell)
                        .any(|neighbour| territory_of_cell[neighbour] < RESERVED)
                })
                .collect();
            if frontier.is_empty() {
                return;
            }
            let cell = frontier[random.index_below(frontier.len())];
            let neighbouring_territories = cell_neighbours(size, cell)
                .map(|neighbour| self.territory_of_cell[neighbour])
                .filter(|territory| *territory < RESERVED);
            let smallest = neighbouring_territories
                .min_by_key(|territory| self.cells_per_territory[*territory as usize]);
            if let Some(territory) = smallest {
                self.territory_of_cell[cell] = territory;
                self.cells_per_territory[territory as usize] += 1;
            }
        }
    }

    /// Whether each two territories share an edge.
    pub(super) fn touching_territories(&self) -> Vec<Vec<bool>> {
        let count = self.cells_per_territory.len();
        let mut touching = vec![vec![false; count]; count];
        for cell in 0..self.territory_of_cell.len() {
            for neighbour in cell_neighbours(self.size, cell) {
                let first = self.territory_of_cell[cell] as usize;
                let second = self.territory_of_cell[neighbour] as usize;
                if first < count && second < count {
                    touching[first][second] |= first != second;
                }
            }
        }
        touching
    }
}

/// Pairs every territory of `unpaired_territories` with one it touches, trying the choices in a
/// seeded order, and gives up once `pairings_left` runs out. Whether all were paired.
pub(super) fn pair_touching_territories(
    unpaired_territories: &[usize],
    touching_territories: &[Vec<bool>],
    random: &mut SeededRandom,
    territory_pairs: &mut Vec<[usize; 2]>,
    pairings_left: &mut usize,
) -> bool {
    let Some((first, rest)) = unpaired_territories.split_first() else {
        return true;
    };
    if *pairings_left == 0 {
        return false;
    }
    *pairings_left -= 1;
    let mut touching_partners: Vec<usize> = rest
        .iter()
        .copied()
        .filter(|other| touching_territories[*first][*other])
        .collect();
    random.shuffle(&mut touching_partners);
    for partner in touching_partners {
        territory_pairs.push([*first, partner]);
        let still_unpaired: Vec<usize> = rest
            .iter()
            .copied()
            .filter(|other| *other != partner)
            .collect();
        if pair_touching_territories(
            &still_unpaired,
            touching_territories,
            random,
            territory_pairs,
            pairings_left,
        ) {
            return true;
        }
        territory_pairs.pop();
    }
    false
}
