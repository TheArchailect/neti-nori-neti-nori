//! The tiles still to place, stacked on the scene's tile stacks.

use altar_game_kit::{AssetReference, MOTION_GRAPH_ASSET_KINDS};
use bevy_ecs::prelude::Component;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A node the tiles still to place are stacked on, shared out evenly over every one in the scene.
#[derive(Component, Clone, Copy, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct TileStack {}

/// On the scene's Stacks node.
#[derive(Component, Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct StackedTileSettings {
    /// Shows its set's tile through its `tile` parameter, whether it is there through
    /// `tile_shown`, and its own random through `level_random`.
    #[schemars(extend("x-altar-asset-kinds" = ["prefab"]))]
    pub tile_prefab: AssetReference,
    /// How far each tile is turned at most, either way.
    #[schemars(range(min = 0.0, max = 180.0), extend("x-altar-unit" = "°"))]
    pub largest_turn: f32,
    /// How far each tile lies off its stack's middle at most, in cells.
    #[schemars(range(min = 0.0))]
    pub largest_offset: f32,
}

impl Default for StackedTileSettings {
    fn default() -> Self {
        Self {
            tile_prefab: AssetReference::default(),
            largest_turn: 8.0,
            largest_offset: 0.02,
        }
    }
}

/// The motion graphs the stacked tiles play, on the Stacks node. Each is given `order` (0 to 1 up
/// the stack), `stack_position` (0 to 1 across the stacks), `tiles_beneath` and `level_random`; a
/// meter in them is a cell of the board.
#[derive(Component, Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct StackMotions {
    /// Every tile, as the board enters.
    #[schemars(extend("x-altar-asset-kinds" = MOTION_GRAPH_ASSET_KINDS))]
    pub enter: AssetReference,
    /// A tile given back to its stack.
    #[schemars(extend("x-altar-asset-kinds" = MOTION_GRAPH_ASSET_KINDS))]
    pub land: AssetReference,
    /// A tile taken from its stack: it is gone once this ends.
    #[schemars(extend("x-altar-asset-kinds" = MOTION_GRAPH_ASSET_KINDS))]
    pub leave: AssetReference,
    /// The other tiles of a stack as one is taken or given back.
    #[schemars(extend("x-altar-asset-kinds" = MOTION_GRAPH_ASSET_KINDS))]
    pub settle: AssetReference,
    /// Every tile as the board flips into another set, shown from its `reveal` marker.
    #[schemars(extend("x-altar-asset-kinds" = MOTION_GRAPH_ASSET_KINDS))]
    pub change: AssetReference,
    /// The tiles above one whose new set is taller or lower: they lie at once where they now
    /// belong, and this starts them `start_offset` cells above.
    #[schemars(extend("x-altar-asset-kinds" = MOTION_GRAPH_ASSET_KINDS))]
    pub shift: AssetReference,
}
