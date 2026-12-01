//! The regions' colours: each region gets its own place round a ring of colours, with touching
//! regions placed as far apart as trading places can bring them.

use crate::board::{Board, cell_neighbours};
use crate::seeded_random::SeededRandom;

/// The nearness of two regions in neighbouring places on the ring.
const NEARNESS_OF_NEIGHBOURING_PLACES: u64 = 1 << 32;

impl Board {
    fn touching_regions(&self) -> Vec<Vec<usize>> {
        let mut touching = vec![Vec::new(); self.region_count()];
        for cell in 0..self.region_of_cell.len() {
            for neighbour in cell_neighbours(self.size, cell) {
                let first = self.region_of_cell[cell] as usize;
                let second = self.region_of_cell[neighbour] as usize;
                if first != second && !touching[first].contains(&second) {
                    touching[first].push(second);
                }
            }
        }
        touching
    }

    /// Each region's colour out of `palette_size`, spread evenly round the ring; `seed` shuffles
    /// the starting places.
    pub(crate) fn region_colours(&self, palette_size: usize, seed: u64) -> Vec<usize> {
        let touching_regions = self.touching_regions();
        let region_count = touching_regions.len();
        let mut place_of_region: Vec<usize> = (0..region_count).collect();
        SeededRandom::new(seed).shuffle(&mut place_of_region);
        while trade_places_apart(&mut place_of_region, &touching_regions) {}
        place_of_region
            .into_iter()
            .map(|place| place * palette_size / region_count)
            .collect()
    }
}

/// How near a region's place on the ring is to the places of the regions it touches.
fn nearness_to_touching_regions(
    place_of_region: &[usize],
    touching_regions: &[Vec<usize>],
    region: usize,
) -> u64 {
    let nearness = |other: &usize| {
        let distance = place_of_region[region].abs_diff(place_of_region[*other]);
        let ring_distance = distance.min(place_of_region.len() - distance) as u64;
        NEARNESS_OF_NEIGHBOURING_PLACES / ring_distance.pow(4)
    };
    touching_regions[region].iter().map(nearness).sum()
}

/// Trades the places of every two regions that end up farther from the regions they touch.
/// Whether any traded.
fn trade_places_apart(place_of_region: &mut [usize], touching_regions: &[Vec<usize>]) -> bool {
    let mut traded = false;
    for first in 0..place_of_region.len() {
        for second in first + 1..place_of_region.len() {
            let nearness = |place_of_region: &[usize]| {
                nearness_to_touching_regions(place_of_region, touching_regions, first)
                    + nearness_to_touching_regions(place_of_region, touching_regions, second)
            };
            let before = nearness(place_of_region);
            place_of_region.swap(first, second);
            if nearness(place_of_region) < before {
                traded = true;
            } else {
                place_of_region.swap(first, second);
            }
        }
    }
    traded
}
