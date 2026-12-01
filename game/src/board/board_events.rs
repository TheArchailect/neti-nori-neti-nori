//! What happens to the board's cells on each event: entering once the generator has placed them,
//! placing and lifting tiles, marks, hover, completing, and dissolving through the board's spread.
//! Timing lives in the motion graphs; the game only waits for them to finish.

use altar_game_kit::{
    AssetReference, MotionPlay, MotionValue, clear_spread, ignite_spread, motion_start, named_part,
    play_effect, play_motion, stop_motion,
};
use bevy_ecs::prelude::{Entity, World};
use glam::Vec3;
use neti_nori_puzzle_rules::TileStanding;

use crate::authoring_contract::motion_interface::{
    AXIS_MOTION_PARAMETER, ENTERED_MARKER, ORDER_MOTION_PARAMETER,
};
use crate::authoring_contract::prefab_interface::{
    BOARD_CELL_PART, CELL_PREFAB, MARK_PART, TILE_PART, report_missing_interface,
};
use crate::board::board_cells::{
    cell_entities_of, cell_position, cell_world_position, scale_board_to_cell_width,
};
use crate::flips::{flip_board, flip_finished};
use crate::session::{AwaitedMotion, Phase, Session};
use crate::settings::{BoardSettings, CellMotions};
use crate::sounds::{play_board_sound, play_cell_sound, play_cell_sound_without_material};
use crate::tile_stacks::enter_tile_stacks;

fn play_cell_motion(
    world: &mut World,
    entity: Entity,
    motion: &AssetReference,
    order: f32,
    axis: Vec3,
) {
    let parameters = vec![
        (ORDER_MOTION_PARAMETER.to_owned(), MotionValue::from(order)),
        (AXIS_MOTION_PARAMETER.to_owned(), MotionValue::from(axis)),
    ];
    play_motion(
        world,
        entity,
        motion,
        MotionPlay {
            parameters,
            looping: false,
            start: None,
        },
    );
}

/// How far across the board `cell` lies from `from_cell`, from 0 to 1.
fn order_from(session: &Session, from_cell: usize, cell: usize) -> f32 {
    let size = session.board_size();
    let position = |cell: usize| Vec3::new((cell % size) as f32, 0.0, (cell / size) as f32);
    position(cell).distance(position(from_cell))
        / ((size.max(2) - 1) as f32 * std::f32::consts::SQRT_2)
}

fn motions_of_shown_set(settings: &BoardSettings, session: &Session, cell: usize) -> CellMotions {
    let set = settings.sets.get(session.shown_looks[cell].set);
    set.map(|set| set.motions.clone()).unwrap_or_default()
}

/// The tile part of a cell's copy, where tile motions play.
fn tile_part_of(world: &World, copy: Entity) -> Entity {
    named_part(world, copy, TILE_PART).unwrap_or(copy)
}

/// Takes the board's cells once the generator has placed every one, and scales the board to the
/// rules' width; nothing of the board before stays.
pub fn take_placed_cells(world: &mut World, session: &mut Session, settings: &BoardSettings) {
    let (board, size) = (session.board_entity, session.board_size());
    let Some(cell_entities) = cell_entities_of(world, board, size) else {
        return;
    };
    clear_spread(world, board);
    scale_board_to_cell_width(world, board, settings.rules.board_width / size as f32);
    session.cell_entities = cell_entities;
    if let Some(&first) = session.cell_entities.first() {
        report_missing_interface(world, first, &CELL_PREFAB);
    }
    session.phase = Phase::Placed;
}

/// Starts the board's entrance, and its stacked tiles'.
pub fn enter_board(world: &mut World, session: &mut Session, settings: &BoardSettings) {
    for cell in 0..session.cell_entities.len() {
        let copy = session.cell_entities[cell];
        let enter = motions_of_shown_set(settings, session, cell).enter;
        play_cell_motion(world, copy, &enter, order_from(session, 0, cell), Vec3::X);
        session
            .awaited_motions
            .insert(copy, (AwaitedMotion::Enter, cell));
    }
    enter_tile_stacks(world, session, settings);
    session.phase = Phase::Entering;
    play_board_sound(world, session, settings, &settings.board_audio.enter);
}

/// Plays what placing or lifting a tile calls for, and flips the board when it is redrawn.
pub fn place_or_lift_tile(
    world: &mut World,
    session: &mut Session,
    settings: &BoardSettings,
    cell: usize,
) {
    let (copy, motions) = (
        session.cell_entities[cell],
        motions_of_shown_set(settings, session, cell),
    );
    let was_invalid = session.is_invalid();
    let Some(change) = session.place_or_lift_tile(cell) else {
        play_cell_motion(world, copy, &motions.shake, 0.0, Vec3::X);
        return;
    };
    let tile = tile_part_of(world, copy);
    if session.cell_has_tile[cell] {
        play_cell_motion(world, tile, &motions.place, 0.0, Vec3::X);
        play_cell_sound(world, session, settings, &settings.board_audio.place, cell);
    } else {
        play_cell_motion(world, tile, &motions.lift, 0.0, Vec3::X);
        play_cell_sound(world, session, settings, &settings.board_audio.lift, cell);
        session.tile_lifting[cell] = true;
        session
            .awaited_motions
            .insert(tile, (AwaitedMotion::TileLift, cell));
    }
    if !was_invalid && session.is_invalid() {
        play_cell_sound(
            world,
            session,
            settings,
            &settings.board_audio.invalid_move,
            cell,
        );
    }
    play_standing_changes(world, session, settings, &change.standings_before);
    if change.board_redrawn {
        flip_board(world, session, settings, cell);
    }
}

/// Sets or takes off the player's mark, with its sound and its set's mark place or lift; a lifted
/// mark shows until its lift ends.
pub fn toggle_mark(
    world: &mut World,
    session: &mut Session,
    settings: &BoardSettings,
    cell: usize,
) {
    session.toggle_mark(cell);
    let board_audio = &settings.board_audio;
    let sound = if session.cell_has_mark[cell] {
        &board_audio.mark_place
    } else {
        &board_audio.mark_lift
    };
    play_cell_sound_without_material(world, session, sound, cell);
    let motions = motions_of_shown_set(settings, session, cell);
    let Some(mark) = named_part(world, session.cell_entities[cell], MARK_PART) else {
        return;
    };
    if session.cell_has_mark[cell] {
        play_cell_motion(world, mark, &motions.mark_place, 0.0, Vec3::X);
    } else if !motions.mark_lift.is_empty() {
        play_cell_motion(world, mark, &motions.mark_lift, 0.0, Vec3::X);
        session.mark_lifting[cell] = true;
        session
            .awaited_motions
            .insert(mark, (AwaitedMotion::MarkLift, cell));
    }
}

/// Plays the domino motion and effect on tiles that just formed a domino, and shakes tiles that
/// are newly touching too many.
fn play_standing_changes(
    world: &mut World,
    session: &mut Session,
    settings: &BoardSettings,
    before: &[TileStanding],
) {
    for (cell, standing) in session.tile_standings.clone().into_iter().enumerate() {
        let copy = session.cell_entities[cell];
        let set = settings.sets.get(session.shown_looks[cell].set);
        let motions = set.map(|set| set.motions.clone()).unwrap_or_default();
        let in_domino = |standing: TileStanding| matches!(standing, TileStanding::InDomino { .. });
        if in_domino(standing) && !in_domino(before[cell]) {
            play_cell_motion(
                world,
                tile_part_of(world, copy),
                &motions.domino,
                0.0,
                Vec3::X,
            );
            let position = cell_world_position(world, session.board_entity, copy);
            if let Some(set) = set {
                play_effect(world, &set.effects.domino, position);
            }
        }
        if standing == TileStanding::TouchingTooMany
            && before[cell] != TileStanding::TouchingTooMany
        {
            play_cell_motion(world, copy, &motions.shake, 0.0, Vec3::X);
        }
    }
}

/// A cell's enter reached its `entered` marker: the cell counts as entered, so play may start while
/// the motion plays on.
pub fn entered_marker_reached(
    world: &mut World,
    session: &mut Session,
    entity: Entity,
    marker: &str,
) {
    let entering = session
        .awaited_motions
        .get(&entity)
        .is_some_and(|(motion, _)| *motion == AwaitedMotion::Enter);
    if marker == ENTERED_MARKER && entering {
        motion_finished(world, session, entity);
    }
}

pub fn motion_finished(world: &mut World, session: &mut Session, entity: Entity) {
    let Some((motion, index)) = session.awaited_motions.remove(&entity) else {
        return;
    };
    match motion {
        AwaitedMotion::Flip => flip_finished(session, index),
        AwaitedMotion::TileLift => session.tile_lifting[index] = false,
        AwaitedMotion::MarkLift => session.mark_lifting[index] = false,
        AwaitedMotion::StackedTileLeave => session.tile_stacks.leave_finished(index),
        AwaitedMotion::StackedTileChange => session.tile_stacks.change_finished(index),
        AwaitedMotion::Enter | AwaitedMotion::Complete => {}
    }
    let still_awaited = |wanted: AwaitedMotion| {
        session
            .awaited_motions
            .values()
            .any(|(motion, _)| *motion == wanted)
    };
    if session.phase == Phase::Entering && !still_awaited(AwaitedMotion::Enter) {
        session.phase = Phase::Playing;
    }
    if session.phase == Phase::Completing && !still_awaited(AwaitedMotion::Complete) {
        dissolve_board(world, session);
    }
}

/// Completes the board once it is solved and no flip is still playing.
pub fn complete_when_solved(world: &mut World, session: &mut Session, settings: &BoardSettings) {
    if session.phase != Phase::Playing
        || session.is_flipping()
        || !session.board.is_solved_by(&session.cell_has_tile)
    {
        return;
    }
    let from_cell = session.last_placed_cell.unwrap_or(0);
    for cell in 0..session.cell_entities.len() {
        let copy = session.cell_entities[cell];
        let complete = motions_of_shown_set(settings, session, cell).complete;
        play_cell_motion(
            world,
            copy,
            &complete,
            order_from(session, from_cell, cell),
            Vec3::X,
        );
        session
            .awaited_motions
            .insert(copy, (AwaitedMotion::Complete, cell));
    }
    session.phase = Phase::Completing;
    play_board_sound(world, session, settings, &settings.board_audio.solved);
}

/// Ignites the board's spread from the last tile placed, which dissolves the board.
fn dissolve_board(world: &mut World, session: &mut Session) {
    let from_cell = session.last_placed_cell.unwrap_or(0);
    let ignition = cell_position(world, session.cell_entities[from_cell]);
    ignite_spread(world, session.board_entity, Some(ignition));
    session.phase = Phase::Dissolving;
}

/// Plays the hover on the board cell under the pointer and its mark, stopping it where the pointer
/// left, and the tile hover on the tile standing there.
pub fn follow_hover(
    world: &mut World,
    session: &mut Session,
    settings: &BoardSettings,
    hovered_cell: Option<usize>,
) {
    if hovered_cell != session.hovered_cell {
        move_board_cell_hover(world, session, settings, hovered_cell);
    }
    follow_tile_hover(world, session, settings, hovered_cell);
}

/// Moves the hover from the board cell and mark the pointer left to those under it, with the hover
/// sound; the mark's own place or lift plays on.
fn move_board_cell_hover(
    world: &mut World,
    session: &mut Session,
    settings: &BoardSettings,
    hovered_cell: Option<usize>,
) {
    let hovering_parts = |world: &World, cell: usize| {
        let copy = session.cell_entities[cell];
        [BOARD_CELL_PART, MARK_PART].map(|part| named_part(world, copy, part))
    };
    if let Some(cell) = session.hovered_cell {
        let motion = std::mem::take(&mut session.hover_motion);
        for part in hovering_parts(world, cell).into_iter().flatten() {
            stop_motion(world, part, &motion);
        }
    }
    if let Some(cell) = hovered_cell {
        play_cell_sound(world, session, settings, &settings.board_audio.hover, cell);
        session.hover_motion = motions_of_shown_set(settings, session, cell).hover;
        for part in hovering_parts(world, cell).into_iter().flatten() {
            let play = MotionPlay {
                parameters: Vec::new(),
                looping: true,
                start: None,
            };
            play_motion(world, part, &session.hover_motion, play);
        }
    }
    session.hovered_cell = hovered_cell;
}

/// Plays the tile hover on the tile standing on the hovered cell, in step with its board cell's
/// hover, and stops it where the pointer left or the tile was lifted.
fn follow_tile_hover(
    world: &mut World,
    session: &mut Session,
    settings: &BoardSettings,
    hovered_cell: Option<usize>,
) {
    let cell_with_tile =
        hovered_cell.filter(|cell| session.cell_has_tile[*cell] && !session.tile_lifting[*cell]);
    let tile = cell_with_tile.map(|cell| tile_part_of(world, session.cell_entities[cell]));
    if tile
        == session
            .hovered_tile
            .as_ref()
            .map(|(hovered_tile, _)| *hovered_tile)
    {
        return;
    }
    if let Some((previous_tile, motion)) = session.hovered_tile.take() {
        stop_motion(world, previous_tile, &motion);
    }
    let (Some(cell), Some(tile)) = (cell_with_tile, tile) else {
        return;
    };
    let motions = motions_of_shown_set(settings, session, cell);
    let board_cell = named_part(world, session.cell_entities[cell], BOARD_CELL_PART);
    let start = board_cell.and_then(|board_cell| motion_start(world, board_cell, &motions.hover));
    play_motion(
        world,
        tile,
        &motions.tile_hover,
        MotionPlay {
            parameters: Vec::new(),
            looping: true,
            start,
        },
    );
    session.hovered_tile = Some((tile, motions.tile_hover));
}
