//! Drawing boards true to an answer: connected regions that each hold exactly two answer tiles.

mod border_moves;
mod territories;

pub(crate) use border_moves::move_random_border_cell;
#[cfg(feature = "puzzle_set_generation")]
pub(crate) use border_moves::{BorderMove, border_moves_of_cell};

use crate::board::Board;
use crate::dominoes::Domino;
use crate::seeded_random::SeededRandom;
use territories::{TerritoryGrowth, pair_touching_territories};

const TERRITORY_PAIRINGS_TRIED: usize = 400;

/// Each domino of `dominoes_with_own_region` becomes a two-cell region. A territory grows around
/// every other answer tile, then touching territories join in pairs, so an answer domino may span
/// two regions. None when the territories cannot all be grown or paired.
pub(crate) fn board_true_to_answer(
    size: usize,
    answer: &[Domino],
    dominoes_with_own_region: &[Domino],
    random: &mut SeededRandom,
) -> Option<Board> {
    let reserved_cells: Vec<usize> = dominoes_with_own_region.iter().flatten().copied().collect();
    let other_dominoes = answer
        .iter()
        .filter(|domino| !dominoes_with_own_region.contains(domino));
    let centre_cells: Vec<usize> = other_dominoes.flatten().copied().collect();
    let growth = TerritoryGrowth::around(size, &centre_cells, &reserved_cells, random)?;
    let mut unpaired_territories: Vec<usize> = (0..centre_cells.len()).collect();
    random.shuffle(&mut unpaired_territories);
    let mut territory_pairs = Vec::new();
    let mut pairings_left = TERRITORY_PAIRINGS_TRIED;
    let touching_territories = growth.touching_territories();
    let all_paired = pair_touching_territories(
        &unpaired_territories,
        &touching_territories,
        random,
        &mut territory_pairs,
        &mut pairings_left,
    );
    if !all_paired {
        return None;
    }
    let mut region_of_territory = vec![0u16; centre_cells.len()];
    for (pair_index, pair) in territory_pairs.iter().enumerate() {
        let region = (dominoes_with_own_region.len() + pair_index) as u16;
        pair.iter()
            .for_each(|territory| region_of_territory[*territory] = region);
    }
    // Reserved cells have no territory: their two-cell regions are set below.
    let mut region_of_cell: Vec<u16> = growth
        .territory_of_cell
        .iter()
        .map(|territory| {
            region_of_territory
                .get(*territory as usize)
                .copied()
                .unwrap_or(0)
        })
        .collect();
    for (region, domino) in dominoes_with_own_region.iter().enumerate() {
        domino
            .iter()
            .for_each(|cell| region_of_cell[*cell] = region as u16);
    }
    Some(Board {
        size,
        region_of_cell,
    })
}
