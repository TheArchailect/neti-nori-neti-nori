//! The frame system: starts and ends the session with the simulation, and runs one frame of it
//! from the pointer and the engine's motion and spread events.

use altar_game_kit::{
    GamePointer, MotionFinished, MotionMarker, SimulationControl, SpreadFinished,
};
use bevy_ecs::message::{MessageCursor, Messages};
use bevy_ecs::prelude::{Entity, Resource, World};
use glam::Vec3;

use crate::board::board_cells::cell_under_ray;
use crate::board::board_events::{
    complete_when_solved, enter_board, entered_marker_reached, follow_hover, motion_finished,
    place_or_lift_tile, take_placed_cells, toggle_mark,
};
use crate::board::board_mesh_states::follow_board_mesh_states;
use crate::board::cell_looks::show_cell_looks;
use crate::flips::{follow_flips, reveal_marker_reached};
use crate::session::{Phase, Session};
use crate::settings::{BoardSettings, board_and_settings};
use crate::tile_stacks::{fill_tile_stacks, follow_tile_stacks, lay_out_tile_stacks};
use crate::weather::{end_weather, follow_weather};

#[derive(Resource, Default)]
pub struct PlayState {
    pub session: Option<Session>,
    motion_finished_cursor: MessageCursor<MotionFinished>,
    motion_marker_cursor: MessageCursor<MotionMarker>,
    spread_finished_cursor: MessageCursor<SpreadFinished>,
}

#[derive(Default)]
struct EngineEvents {
    /// Each entity whose motion reached a marker, with the marker's name.
    markers_reached: Vec<(Entity, String)>,
    finished_motions: Vec<Entity>,
    board_dissolved: bool,
}

struct PointerInput {
    left_pressed: bool,
    right_pressed: bool,
    /// Start and direction.
    ray: Option<(Vec3, Vec3)>,
}

fn take_engine_events(world: &mut World, board_entity: Entity) -> EngineEvents {
    let mut play = world.remove_resource::<PlayState>().unwrap_or_default();
    let mut events = EngineEvents::default();
    if let Some(messages) = world.get_resource::<Messages<MotionMarker>>() {
        let read = play.motion_marker_cursor.read(messages);
        events.markers_reached = read
            .map(|message| (message.entity, message.marker.clone()))
            .collect();
    }
    if let Some(messages) = world.get_resource::<Messages<MotionFinished>>() {
        events.finished_motions = play
            .motion_finished_cursor
            .read(messages)
            .map(|message| message.entity)
            .collect();
    }
    let spreads = world.get_resource::<Messages<SpreadFinished>>();
    events.board_dissolved = spreads.is_some_and(|messages| {
        play.spread_finished_cursor
            .read(messages)
            .any(|message| message.entity == board_entity)
    });
    world.insert_resource(play);
    events
}

/// Exclusive system.
pub fn run_play(world: &mut World) {
    let control = world.resource::<SimulationControl>();
    let (in_session, paused) = (control.in_session, control.paused);
    let mut pointer = world.get_resource_or_init::<GamePointer>();
    let pointer = PointerInput {
        left_pressed: pointer.take_left_press(),
        right_pressed: pointer.take_right_press(),
        ray: pointer.ray,
    };
    let Some((board_entity, settings)) = board_and_settings(world) else {
        return;
    };
    let running = world.resource_mut::<PlayState>().session.take();
    let session = match (in_session, running) {
        (true, None) => Some(Session::start(world, board_entity, &settings)),
        (true, Some(session)) => Some(session),
        (false, Some(session)) => {
            session.end(world);
            end_weather(world);
            None
        }
        (false, None) => None,
    };
    let Some(mut session) = session else {
        return;
    };
    if session.phase == Phase::Placing {
        take_placed_cells(world, &mut session, &settings);
    }
    if session.phase == Phase::Placed {
        show_cell_looks(world, &session, &settings);
        fill_tile_stacks(world, &mut session, &settings);
        lay_out_tile_stacks(world, &session, &settings);
    }
    if !paused {
        follow_weather(world, session.board_size());
        play_frame(world, &mut session, &settings, &pointer);
    }
    world.resource_mut::<PlayState>().session = Some(session);
}

fn play_frame(
    world: &mut World,
    session: &mut Session,
    settings: &BoardSettings,
    pointer: &PointerInput,
) {
    if session.phase == Phase::Placed {
        enter_board(world, session, settings);
    }
    let events = take_engine_events(world, session.board_entity);
    for (entity, marker) in &events.markers_reached {
        reveal_marker_reached(session, *entity, marker);
        entered_marker_reached(world, session, *entity, marker);
    }
    for entity in events.finished_motions {
        motion_finished(world, session, entity);
    }
    follow_flips(world, session, settings);
    follow_board_mesh_states(world, session, settings);
    if events.board_dissolved && session.phase == Phase::Dissolving {
        session.phase = Phase::Dissolved;
    }
    if session.phase == Phase::Dissolved {
        let next_level = session.level + 1;
        session.begin_level(world, settings, next_level);
        return;
    }
    if session.phase == Phase::Placing {
        return;
    }
    let playing = session.phase == Phase::Playing;
    let hovered_cell = pointer
        .ray
        .filter(|_| playing)
        .and_then(|ray| cell_under_ray(world, session.board_entity, &session.cell_entities, ray));
    follow_hover(world, session, settings, hovered_cell);
    if pointer.left_pressed
        && playing
        && let Some(cell) = hovered_cell
    {
        place_or_lift_tile(world, session, settings, cell);
    }
    if pointer.right_pressed
        && playing
        && let Some(cell) = hovered_cell
    {
        toggle_mark(world, session, settings, cell);
    }
    complete_when_solved(world, session, settings);
    show_cell_looks(world, session, settings);
    follow_tile_stacks(world, session, settings);
    lay_out_tile_stacks(world, session, settings);
}
