//! The states the game hands the board cell's and tile's materials, which switch on them.

use altar_game_kit::ShadingChoice;
use neti_nori_puzzle_rules::TileStanding;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoardCellState {
    Default,
    RegionFilled,
    RegionOverfilled,
    Domino,
    Invalid,
}

impl ShadingChoice for BoardCellState {
    const NAME: &'static str = "BoardCellState";
    const VARIANTS: &'static [&'static str] = &[
        "Default",
        "RegionFilled",
        "RegionOverfilled",
        "Domino",
        "Invalid",
    ];

    fn index(&self) -> usize {
        *self as usize
    }
}

/// A tile's standing as its materials see it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TileStandingChoice {
    Alone,
    Paired,
    Invalid,
}

impl TileStandingChoice {
    pub fn of(standing: TileStanding) -> Self {
        match standing {
            TileStanding::InDomino { .. } => Self::Paired,
            TileStanding::TouchingTooMany => Self::Invalid,
            TileStanding::NoTile | TileStanding::Alone => Self::Alone,
        }
    }
}

impl ShadingChoice for TileStandingChoice {
    const NAME: &'static str = "TileStanding";
    const VARIANTS: &'static [&'static str] = &["Alone", "Paired", "Invalid"];

    fn index(&self) -> usize {
        *self as usize
    }
}
