//! The components of a set of the board's looks, on the set's prefab. The board shows the next
//! set for each domino made, and the one before for each broken.

use altar_game_kit::{
    AssetReference, MOTION_GRAPH_ASSET_KINDS, PARTICLE_GRAPH_ASSET_KINDS, SoundValue,
    audio_parameter_named,
};
use bevy_ecs::prelude::Component;
use glam::Quat;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::f32::consts::FRAC_PI_2;

use crate::authoring_contract::sound_interface::MATERIAL_SOUND_PARAMETER;

/// A turn of a board cell about its middle, counterclockwise seen from above.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum BoardCellTurn {
    #[default]
    Degrees0,
    Degrees90,
    Degrees180,
    Degrees270,
}

impl BoardCellTurn {
    pub fn rotation(self) -> Quat {
        Quat::from_rotation_y(FRAC_PI_2 * f32::from(self as u8))
    }
}

/// The beats the board flips on: its cells in even groups outward from the tile just played, one
/// group a beat.
#[derive(Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct FlipBeats {
    pub count: usize,
    /// Between two beats.
    #[schemars(extend("x-altar-unit" = "s"))]
    pub interval: f32,
}

impl Default for FlipBeats {
    fn default() -> Self {
        Self {
            count: 8,
            interval: 0.07,
        }
    }
}

/// A way the board spreads its flips from the tile just played.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum FlipSpread {
    /// In rings outward from the tile, each cell tipping away from it.
    #[default]
    Radial,
    /// In lines across the board from the edge nearest the tile, every cell tipping the same way.
    Sweep,
    /// As a sweep, in diagonal lines from the corner nearest the tile.
    Diagonal,
    /// Around the tile like a clock's hand, from a random hour and either way round.
    Clock,
    /// In a random order, the tile first, each cell tipping away from it.
    Scatter,
}

/// A set's board cells, its tile, and how the board flips into it.
#[derive(Component, Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct SetLook {
    /// Read in rows of `stamp_width` and repeated across the board: `a, b, b, a` with a width of
    /// two is a checker.
    #[schemars(extend("x-altar-asset-kinds" = ["prefab"]))]
    pub board_cells: Vec<AssetReference>,
    pub stamp_width: usize,
    /// Read and repeated as the board cells are; none leaves them unturned.
    pub board_cell_turns: Vec<BoardCellTurn>,
    #[schemars(extend("x-altar-asset-kinds" = ["prefab"]))]
    pub tile: AssetReference,
    /// How tall the tile stands in a stack, in cells.
    #[schemars(range(min = 0.0))]
    pub tile_height: f32,
    /// Plays on each cell as the board flips into the set, which shows from its `reveal` marker.
    /// It is given `order`, `axis`, `column`, `row` and `level_random`.
    #[schemars(extend("x-altar-asset-kinds" = MOTION_GRAPH_ASSET_KINDS))]
    pub flip: AssetReference,
    pub flip_beats: FlipBeats,
    /// One is picked at random for each flip; none spreads radially.
    pub flip_spreads: Vec<FlipSpread>,
}

impl Default for SetLook {
    fn default() -> Self {
        Self {
            board_cells: Vec::new(),
            stamp_width: 0,
            board_cell_turns: Vec::new(),
            tile: AssetReference::default(),
            tile_height: 0.1,
            flip: AssetReference::default(),
            flip_beats: FlipBeats::default(),
            flip_spreads: Vec::new(),
        }
    }
}

/// The motion graphs a set's cells play. Each is given `order` (0 to 1 across the board from where
/// the event began) and `axis`.
#[derive(Component, Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct CellMotions {
    /// On each cell as the board enters; play starts once every cell's enter ends or reaches its
    /// `entered` marker.
    #[schemars(extend("x-altar-asset-kinds" = MOTION_GRAPH_ASSET_KINDS))]
    pub enter: AssetReference,
    #[schemars(extend("x-altar-asset-kinds" = MOTION_GRAPH_ASSET_KINDS))]
    pub hover: AssetReference,
    /// Loops on the tile standing on the cell under the pointer.
    #[schemars(extend("x-altar-asset-kinds" = MOTION_GRAPH_ASSET_KINDS))]
    pub tile_hover: AssetReference,
    #[schemars(extend("x-altar-asset-kinds" = MOTION_GRAPH_ASSET_KINDS))]
    pub place: AssetReference,
    #[schemars(extend("x-altar-asset-kinds" = MOTION_GRAPH_ASSET_KINDS))]
    pub lift: AssetReference,
    #[schemars(extend("x-altar-asset-kinds" = MOTION_GRAPH_ASSET_KINDS))]
    pub domino: AssetReference,
    #[schemars(extend("x-altar-asset-kinds" = MOTION_GRAPH_ASSET_KINDS))]
    pub shake: AssetReference,
    #[schemars(extend("x-altar-asset-kinds" = MOTION_GRAPH_ASSET_KINDS))]
    pub complete: AssetReference,
    /// On the player's mark as it is set.
    #[schemars(extend("x-altar-asset-kinds" = MOTION_GRAPH_ASSET_KINDS))]
    pub mark_place: AssetReference,
    /// On the player's mark as it is taken off; the mark shows until it ends.
    #[schemars(extend("x-altar-asset-kinds" = MOTION_GRAPH_ASSET_KINDS))]
    pub mark_lift: AssetReference,
}

#[derive(Component, Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct SetEffects {
    /// Where a domino forms.
    #[schemars(extend("x-altar-asset-kinds" = PARTICLE_GRAPH_ASSET_KINDS))]
    pub domino: AssetReference,
}

/// The material the board's sounds about the set are given.
#[derive(Component, Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct SetSound {
    #[schemars(extend("x-altar-declared-by-asset" = audio_parameter_named(MATERIAL_SOUND_PARAMETER)))]
    pub material: Option<SoundValue>,
}
