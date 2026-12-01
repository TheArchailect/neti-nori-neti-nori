use altar_game_kit::Sound;
use bevy_ecs::prelude::Component;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::authoring_contract::sound_interface::{
    DIRECTION_SOUND_PARAMETER, DISTANCE_SOUND_PARAMETER, MATERIAL_SOUND_PARAMETER,
    NOTE_SOUND_PARAMETER,
};

/// The board's sounds, on the scene's Audio node, each given the material of the set it is about;
/// the mark's sounds are given nothing.
#[derive(Component, Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct BoardAudio {
    /// The board enters.
    #[schemars(extend("x-altar-given" = [MATERIAL_SOUND_PARAMETER]))]
    pub enter: Sound,
    #[schemars(extend("x-altar-given" = [MATERIAL_SOUND_PARAMETER]))]
    pub place: Sound,
    #[schemars(extend("x-altar-given" = [MATERIAL_SOUND_PARAMETER]))]
    pub lift: Sound,
    #[schemars(extend("x-altar-given" = [MATERIAL_SOUND_PARAMETER]))]
    pub solved: Sound,
    /// The board flips into the next set, or the one before.
    #[schemars(extend("x-altar-given" = [MATERIAL_SOUND_PARAMETER, DIRECTION_SOUND_PARAMETER]))]
    pub shift: Sound,
    /// A group of cells flips; its note rises into the next set and falls into the one before.
    #[schemars(extend("x-altar-given" = [MATERIAL_SOUND_PARAMETER, DIRECTION_SOUND_PARAMETER, NOTE_SOUND_PARAMETER]))]
    pub flip: Sound,
    /// The pointer moves onto a cell.
    #[schemars(extend("x-altar-given" = [MATERIAL_SOUND_PARAMETER]))]
    pub hover: Sound,
    /// A move makes the board invalid, in the material of the cell moved on.
    #[schemars(extend("x-altar-given" = [MATERIAL_SOUND_PARAMETER]))]
    pub invalid_move: Sound,
    pub mark_place: Sound,
    pub mark_lift: Sound,
}

/// The weather's sounds, on the scene's Audio node.
#[derive(Component, Clone, Debug, Default, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct WeatherAudio {
    /// After a strike, as long after as sound takes to come from there.
    #[schemars(extend("x-altar-given" = [DISTANCE_SOUND_PARAMETER]))]
    pub thunder: Sound,
}
