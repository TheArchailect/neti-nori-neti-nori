use altar_game_kit::{EnvironmentValues, SceneEntityIdentifier};
use bevy_ecs::prelude::Component;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// How the weather grows with the boards: from calm to severe, with lightning once severe enough.
#[derive(Component, Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct WeatherSettings {
    /// The environment of boards as small as `calm_board_size`; a dash is as the graph has it.
    pub calm: EnvironmentValues,
    /// The environment of boards as large as `severe_board_size`; a dash is as the graph has it.
    pub severe: EnvironmentValues,
    pub calm_board_size: usize,
    pub severe_board_size: usize,
    /// How long the environment takes to change as a board arrives.
    #[schemars(extend("x-altar-unit" = "s"))]
    pub environment_blend: f32,
    pub lightning: LightningSettings,
}

impl Default for WeatherSettings {
    fn default() -> Self {
        Self {
            calm: EnvironmentValues::default(),
            severe: EnvironmentValues::default(),
            calm_board_size: 4,
            severe_board_size: 8,
            environment_blend: 8.0,
            lightning: LightningSettings::default(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(default)]
pub struct LightningSettings {
    /// The spot light that flashes; it is dark between strikes.
    pub flash_light: Option<SceneEntityIdentifier>,
    /// The power of the nearest strike's flash.
    #[schemars(extend("x-altar-unit" = "lm"))]
    pub flash_power: f32,
    /// The camera a flash exposes brighter.
    pub flash_camera: Option<SceneEntityIdentifier>,
    /// How much brighter at the nearest strike.
    #[schemars(extend("x-altar-unit" = "stops"))]
    pub flash_exposure: f32,
    /// How severe the weather, from 0 to 1, has to be for lightning to strike.
    pub strike_from_severity: f32,
    /// Between strikes as they begin.
    #[schemars(extend("x-altar-unit" = "s"))]
    pub rarest_interval: f32,
    /// Between strikes in the severest weather.
    #[schemars(extend("x-altar-unit" = "s"))]
    pub soonest_interval: f32,
    /// How far the farthest strike is; its thunder comes as much later as sound takes.
    #[schemars(extend("x-altar-unit" = "m"))]
    pub farthest_distance: f32,
}

impl Default for LightningSettings {
    fn default() -> Self {
        Self {
            flash_light: None,
            flash_power: 1.0e10,
            flash_camera: None,
            flash_exposure: 1.0,
            strike_from_severity: 0.5,
            rarest_interval: 40.0,
            soonest_interval: 10.0,
            farthest_distance: 1500.0,
        }
    }
}
