use altar_game_kit::LinearColor;
use bevy_ecs::prelude::Component;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// On the scene's Board, beside its generator.
#[derive(Component, Clone, Debug, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct BoardRules {
    /// Cells along each side of the first board. Each solved board is followed by one a size
    /// larger, up to the largest size the puzzle sets hold; then a new round starts from this one.
    pub first_board_size: usize,
    /// How wide the board stands in meters, whatever its size.
    pub board_width: f32,
    /// How long the regions take to fade out as they change and back in once they settle. The
    /// Board's own meshes read how far they are changing on placement input channel 4.
    #[schemars(range(min = 0.0), extend("x-altar-unit" = "s"))]
    pub region_fade: f32,
    /// How long the board takes to show a move makes it invalid. The Board's own meshes read how
    /// far it shows it on placement input channel 3.
    #[schemars(range(min = 0.0), extend("x-altar-unit" = "s"))]
    pub invalid_rise: f32,
    /// How long the board takes to stop showing it is invalid once the move is put right.
    #[schemars(range(min = 0.0), extend("x-altar-unit" = "s"))]
    pub invalid_fall: f32,
    /// The colour the smoke off the board's edges (the fog of the Board's influence map) turns
    /// toward while the board shows it is invalid.
    pub invalid_smoke_colour: LinearColor,
}

impl Default for BoardRules {
    fn default() -> Self {
        Self {
            first_board_size: 4,
            board_width: 16.0,
            region_fade: 0.3,
            invalid_rise: 0.08,
            invalid_fall: 0.4,
            invalid_smoke_colour: LinearColor([1.0, 0.05, 0.02]),
        }
    }
}
