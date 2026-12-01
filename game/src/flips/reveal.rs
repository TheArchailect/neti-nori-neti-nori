//! A cell flipping into its next look: it plays the flip of the set it flips into, and shows its
//! new look from the flip's `reveal` marker. A flip without the marker reveals as it ends, which is
//! logged once for its set.

use altar_game_kit::{MotionPlay, MotionValue, play_motion, tracing};
use bevy_ecs::prelude::{Entity, World};
use glam::Vec3;

use crate::authoring_contract::motion_interface::{
    AXIS_MOTION_PARAMETER, COLUMN_MOTION_PARAMETER, LEVEL_RANDOM_MOTION_PARAMETER,
    ORDER_MOTION_PARAMETER, REVEAL_MARKER, ROW_MOTION_PARAMETER,
};
use crate::session::{AwaitedMotion, CellLook, Session};
use crate::settings::BoardSettings;

fn flip_parameters(session: &Session, cell: usize) -> Vec<(String, MotionValue)> {
    let size = session.board_size();
    let run = session.flip_run.as_ref();
    let last_index = (size.max(2) - 1) as f32;
    let values = [
        (
            ORDER_MOTION_PARAMETER,
            MotionValue::from(run.map_or(0.0, |run| run.order(cell))),
        ),
        (
            AXIS_MOTION_PARAMETER,
            MotionValue::from(run.map_or(Vec3::X, |run| run.axis(cell))),
        ),
        (
            COLUMN_MOTION_PARAMETER,
            MotionValue::from((cell % size) as f32 / last_index),
        ),
        (
            ROW_MOTION_PARAMETER,
            MotionValue::from((cell / size) as f32 / last_index),
        ),
        (
            LEVEL_RANDOM_MOTION_PARAMETER,
            MotionValue::from(session.cell_level_random(cell)),
        ),
    ];
    values
        .into_iter()
        .map(|(name, value)| (name.to_owned(), value))
        .collect()
}

fn look_flipped_into(session: &Session, cell: usize) -> CellLook {
    match &session.flip_run {
        Some(run) => run.wanted_look(cell),
        None => session.wanted_look(cell),
    }
}

fn reveal_look(session: &mut Session, cell: usize) {
    session.shown_looks[cell] = look_flipped_into(session, cell);
    session.look_revealed[cell] = true;
}

/// Plays the flip of the set a cell flips into where its look changes; a set without a flip shows
/// at once.
pub fn flip_cell(world: &mut World, session: &mut Session, settings: &BoardSettings, cell: usize) {
    let look = look_flipped_into(session, cell);
    if session.shown_looks[cell] == look {
        return;
    }
    let flip = settings.sets.get(look.set).map(|set| &set.look.flip);
    let Some(flip) = flip.filter(|flip| !flip.is_empty()) else {
        return reveal_look(session, cell);
    };
    let parameters = flip_parameters(session, cell);
    let copy = session.cell_entities[cell];
    play_motion(
        world,
        copy,
        flip,
        MotionPlay {
            parameters,
            looping: false,
            start: None,
        },
    );
    session.look_revealed[cell] = false;
    session
        .awaited_motions
        .insert(copy, (AwaitedMotion::Flip, cell));
}

/// Shows what a flip or a stacked tile's change turns into, at its `reveal` marker.
pub fn reveal_marker_reached(session: &mut Session, entity: Entity, marker: &str) {
    if marker != REVEAL_MARKER {
        return;
    }
    match session.awaited_motions.get(&entity) {
        Some(&(AwaitedMotion::Flip, cell)) => reveal_look(session, cell),
        Some(&(AwaitedMotion::StackedTileChange, tile)) => {
            session.tile_stacks.reveal_changed_set(tile)
        }
        _ => {}
    }
}

/// A cell's flip ended: its look shows now if no marker revealed it.
pub fn flip_finished(session: &mut Session, cell: usize) {
    if session.look_revealed[cell] {
        return;
    }
    let set = look_flipped_into(session, cell).set;
    if session.sets_without_reveal_marker.insert(set) {
        tracing::warn!(
            set,
            marker = REVEAL_MARKER,
            "a set's flip has no reveal marker; it reveals as it ends"
        );
    }
    reveal_look(session, cell);
}
