//! Dominoes: two neighbouring tiles with no other neighbouring tile.

use crate::board::cell_neighbours;

/// Two neighbouring cells, the smaller index first.
pub type Domino = [usize; 2];

/// How the tile on a cell stands with its neighbouring tiles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TileStanding {
    NoTile,
    /// A tile with no neighbouring tile.
    Alone,
    /// A tile whose one neighbouring tile has no other neighbouring tile.
    InDomino {
        partner_cell: usize,
    },
    /// A tile with more than one neighbouring tile, or whose neighbouring tile has another.
    TouchingTooMany,
}

pub fn tile_standings(size: usize, cell_has_tile: &[bool]) -> Vec<TileStanding> {
    let neighbouring_tiles = |cell: usize| -> Vec<usize> {
        cell_neighbours(size, cell)
            .filter(|neighbour| cell_has_tile[*neighbour])
            .collect()
    };
    let standing = |cell: usize| {
        if !cell_has_tile[cell] {
            return TileStanding::NoTile;
        }
        match neighbouring_tiles(cell).as_slice() {
            [] => TileStanding::Alone,
            [partner_cell] if neighbouring_tiles(*partner_cell).len() == 1 => {
                TileStanding::InDomino {
                    partner_cell: *partner_cell,
                }
            }
            _ => TileStanding::TouchingTooMany,
        }
    };
    (0..cell_has_tile.len()).map(standing).collect()
}

/// The dominoes the tiles form, skipping tiles touching too many.
pub fn dominoes_of_tiles(size: usize, cell_has_tile: &[bool]) -> Vec<Domino> {
    dominoes_of_standings(&tile_standings(size, cell_has_tile))
}

/// The dominoes the tiles form, or none when any tile is touching too many: no board is drawn for
/// those tiles.
pub fn legal_dominoes(size: usize, cell_has_tile: &[bool]) -> Option<Vec<Domino>> {
    let standings = tile_standings(size, cell_has_tile);
    let legal = !standings.contains(&TileStanding::TouchingTooMany);
    legal.then(|| dominoes_of_standings(&standings))
}

fn dominoes_of_standings(standings: &[TileStanding]) -> Vec<Domino> {
    let domino = |(cell, standing): (usize, &TileStanding)| match standing {
        TileStanding::InDomino { partner_cell } if cell < *partner_cell => {
            Some([cell, *partner_cell])
        }
        _ => None,
    };
    standings.iter().enumerate().filter_map(domino).collect()
}

/// Which cells hold a tile when the tiles are those of `dominoes`.
pub fn tiles_of_dominoes(size: usize, dominoes: &[Domino]) -> Vec<bool> {
    let mut cell_has_tile = vec![false; size * size];
    for cell in dominoes.iter().flatten() {
        cell_has_tile[*cell] = true;
    }
    cell_has_tile
}
