//! The game's console commands, for trying the game out: the weather inspector's buttons use
//! `show_weather`, and `solve` is open to players.

use altar_game_kit::{
    ConsoleCommandOutput, ConsoleCommandResult, ConsoleError, ConsoleRegistrationExtension,
    EngineApplication, NoConsoleArguments,
};
use bevy_ecs::prelude::World;
use neti_nori_puzzle_rules::TileStanding;
use schemars::JsonSchema;
use serde::Deserialize;

use crate::board::board_events::{place_or_lift_tile, toggle_mark};
use crate::play::PlayState;
use crate::session::{Phase, Session};
use crate::settings::{BoardSettings, board_and_settings};
use crate::weather::{show_weather_severity, strike_lightning_now};

#[derive(Deserialize, JsonSchema)]
struct CellArguments {
    column: usize,
    row: usize,
}

#[derive(Deserialize, JsonSchema)]
struct LevelArguments {
    /// From zero; each level's board is a size larger than the last.
    level: usize,
}

#[derive(Deserialize, JsonSchema)]
struct ShowWeatherArguments {
    /// From 0, calm, to 1, severe; the board's own when left out.
    #[serde(default)]
    severity: Option<f32>,
}

fn with_session<Output>(
    world: &mut World,
    run: impl FnOnce(&mut World, &mut Session, &BoardSettings) -> Output,
) -> Result<Output, ConsoleError> {
    let running = world.resource_mut::<PlayState>().session.take();
    let mut session = running.ok_or_else(|| ConsoleError::failed("no session: simulate first"))?;
    let settings = board_and_settings(world)
        .map(|(_, settings)| settings)
        .unwrap_or_default();
    let output = run(world, &mut session, &settings);
    world.resource_mut::<PlayState>().session = Some(session);
    Ok(output)
}

fn status(world: &mut World, _arguments: NoConsoleArguments) -> ConsoleCommandResult {
    let play = world.resource::<PlayState>();
    let session = play
        .session
        .as_ref()
        .ok_or_else(|| ConsoleError::failed("no session: simulate first"))?;
    let count = |wanted: TileStanding| {
        session
            .tile_standings
            .iter()
            .filter(|standing| **standing == wanted)
            .count()
    };
    let tile_stacks = &session.tile_stacks;
    let data = serde_json::json!({
        "level": session.level,
        "board_size": session.board_size(),
        "puzzle_seed": session.puzzle.seed,
        "phase": format!("{:?}", session.phase),
        "cells_placed": session.cell_entities.len(),
        "region_of_cell": session.board.region_of_cell,
        "wanted_set": session.wanted_set(),
        "cell_has_tile": session.cell_has_tile,
        "hovered_cell": session.hovered_cell,
        "tiles_left": session.tiles_left(),
        "tiles_per_stack": (0..tile_stacks.stack_nodes.len()).map(|stack| tile_stacks.tile_count_on(stack)).collect::<Vec<_>>(),
        "domino_set": session.domino_set,
        "cell_has_mark": session.cell_has_mark,
        "tiles_touching_too_many": count(TileStanding::TouchingTooMany),
        "tiles_alone": count(TileStanding::Alone),
        "awaited_motions": session.awaited_motions.len(),
        "solved": session.board.is_solved_by(&session.cell_has_tile),
    });
    Ok(ConsoleCommandOutput::message(format!("{:?}", session.phase)).with_data(data))
}

fn place_or_lift_command(world: &mut World, arguments: CellArguments) -> ConsoleCommandResult {
    with_session(world, |world, session, settings| {
        let cell = arguments.row * session.board_size() + arguments.column;
        if session.phase == Phase::Playing && cell < session.cell_has_tile.len() {
            place_or_lift_tile(world, session, settings, cell);
        }
    })?;
    status(world, NoConsoleArguments::default())
}

fn mark_command(world: &mut World, arguments: CellArguments) -> ConsoleCommandResult {
    with_session(world, |world, session, settings| {
        let cell = arguments.row * session.board_size() + arguments.column;
        if cell < session.cell_has_mark.len() {
            toggle_mark(world, session, settings, cell);
        }
    })?;
    status(world, NoConsoleArguments::default())
}

/// Lifts the wrong tiles, then places the missing ones.
fn solve_command(world: &mut World, _arguments: NoConsoleArguments) -> ConsoleCommandResult {
    with_session(world, |world, session, settings| {
        if session.phase != Phase::Playing {
            return;
        }
        let answer_tiles = session.puzzle.answer_tiles();
        let (to_lift, to_place): (Vec<usize>, Vec<usize>) = (0..answer_tiles.len())
            .filter(|cell| session.cell_has_tile[*cell] != answer_tiles[*cell])
            .partition(|cell| session.cell_has_tile[*cell]);
        for cell in to_lift.into_iter().chain(to_place) {
            place_or_lift_tile(world, session, settings, cell);
        }
    })?;
    status(world, NoConsoleArguments::default())
}

fn start_level_command(world: &mut World, arguments: LevelArguments) -> ConsoleCommandResult {
    with_session(world, |world, session, settings| {
        session.begin_level(world, settings, arguments.level)
    })?;
    status(world, NoConsoleArguments::default())
}

fn strike_lightning_command(
    world: &mut World,
    _arguments: NoConsoleArguments,
) -> ConsoleCommandResult {
    match strike_lightning_now(world) {
        true => Ok(ConsoleCommandOutput::message("lightning strikes")),
        false => Err(ConsoleError::failed("no weather: simulate first")),
    }
}

fn show_weather_command(
    world: &mut World,
    arguments: ShowWeatherArguments,
) -> ConsoleCommandResult {
    match show_weather_severity(world, arguments.severity) {
        true => Ok(ConsoleCommandOutput::message("weather shown")),
        false => Err(ConsoleError::failed("no weather: simulate first")),
    }
}

pub fn register_console_commands(application: &mut EngineApplication) {
    let mut registry = application.console_commands();
    registry.register("neti_nori.status", "The board and how play stands.", status);
    registry.register(
        "neti_nori.place_or_lift",
        "Places a tile on a cell, or lifts it.",
        place_or_lift_command,
    );
    registry.register(
        "neti_nori.mark",
        "Marks a cell, or clears its mark.",
        mark_command,
    );
    registry
        .register("neti_nori.solve", "Plays the answer.", solve_command)
        .for_players();
    registry.register(
        "neti_nori.start_level",
        "Starts a level.",
        start_level_command,
    );
    registry.register(
        "neti_nori.strike_lightning",
        "Has lightning strike.",
        strike_lightning_command,
    );
    registry.register(
        "neti_nori.show_weather",
        "Shows the weather of a severity, or the board's.",
        show_weather_command,
    );
}
