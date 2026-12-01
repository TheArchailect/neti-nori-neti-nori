//! Neti-Nori Neti-Nori: Norinori on a 3D board whose regions change with every domino. The puzzle
//! rules are in `neti_nori_puzzle_rules`; this crate plays them in the engine.

mod authoring_contract;
mod board;
mod console_commands;
mod flips;
mod hashed_random;
mod play;
mod session;
mod settings;
mod sounds;
mod tile_stacks;
mod weather;

use std::process::ExitCode;

use altar_game_kit::{
    EngineApplication, FrameUpdatePhase, SceneRegistrationExtension, register_choice,
};

use authoring_contract::component_keys;
use authoring_contract::shading_choices::{BoardCellState, TileStandingChoice};
use settings::{
    BoardAudio, BoardRules, CellMotions, SetEffects, SetLook, SetSound, StackMotions,
    StackedTileSettings, TileStack, WeatherAudio, WeatherSettings,
};

fn main() -> ExitCode {
    altar_game_kit::run("neti_nori_neti_nori", add_game)
}

fn add_game(application: &mut EngineApplication) {
    application.register_scene_component::<BoardRules>(component_keys::BOARD_RULES);
    application.register_driving_component::<BoardRules>(
        component_keys::BOARD_RULES,
        board::invalid_smoke::INVALID_SMOKE_DRIVE,
    );
    application.register_scene_component::<SetLook>(component_keys::SET_LOOK);
    application.register_scene_component::<CellMotions>(component_keys::CELL_MOTIONS);
    application.register_scene_component::<SetEffects>(component_keys::SET_EFFECTS);
    application.register_scene_component::<SetSound>(component_keys::SET_SOUND);
    application.register_scene_component::<StackedTileSettings>(component_keys::STACKED_TILES);
    application.register_scene_component::<StackMotions>(component_keys::STACK_MOTIONS);
    application.register_scene_component::<BoardAudio>(component_keys::BOARD_AUDIO);
    application.register_scene_component::<WeatherAudio>(component_keys::WEATHER_AUDIO);
    application.register_scene_component::<TileStack>(component_keys::TILE_STACK);
    application
        .inspect_scene_component(component_keys::TILE_STACK, tile_stacks::inspect_tile_stack);
    application.register_scene_component::<WeatherSettings>(component_keys::WEATHER);
    application.inspect_scene_component(component_keys::WEATHER, weather::inspect_weather);
    register_choice::<BoardCellState>();
    register_choice::<TileStandingChoice>();
    application
        .world_mut()
        .insert_resource(play::PlayState::default());
    console_commands::register_console_commands(application);
    application.add_systems(FrameUpdatePhase, play::run_play);
}
