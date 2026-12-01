//! How far, from 0 to 1, the board is in each of two states, handed to the Board's own meshes (its
//! generator's, such as the region outline) on placement inputs; their materials decide the look.
//! - Regions changing: a cell flips into its next look, or the board is not in play. It rises and
//!   falls over the rules' `region_fade`.
//! - Invalid: a tile is touching too many, or a region holds more than two tiles. It rises over the
//!   rules' `invalid_rise` and falls over `invalid_fall`.

use altar_game_kit::{FrameClock, set_placement_input};
use bevy_ecs::prelude::{Entity, World};

use crate::authoring_contract::board_generator_interface::{
    INVALID_INPUT_CHANNEL, REGIONS_CHANGING_INPUT_CHANNEL,
};
use crate::session::{Phase, Session};
use crate::settings::BoardSettings;

fn regions_are_changing(session: &Session) -> bool {
    session.is_flipping() || !matches!(session.phase, Phase::Playing | Phase::Completing)
}

/// `current` moved over a frame of `seconds` toward 1 while `in_state`, taking `rise` seconds for
/// the whole way, and toward 0 otherwise, taking `fall`.
fn moved_toward_state(current: f32, in_state: bool, (rise, fall): (f32, f32), seconds: f32) -> f32 {
    let (target, span) = if in_state { (1.0, rise) } else { (0.0, fall) };
    let largest_step = if span > 0.0 { seconds / span } else { 1.0 };
    current + (target - current).clamp(-largest_step, largest_step)
}

/// Every frame, as the board's meshes may be rebuilt.
pub fn follow_board_mesh_states(
    world: &mut World,
    session: &mut Session,
    settings: &BoardSettings,
) {
    let seconds = world
        .get_resource::<FrameClock>()
        .map_or(0.0, |clock| clock.delta_seconds);
    let rules = &settings.rules;
    let region_fade = (rules.region_fade, rules.region_fade);
    session.regions_changing = moved_toward_state(
        session.regions_changing,
        regions_are_changing(session),
        region_fade,
        seconds,
    );
    let invalid_fade = (rules.invalid_rise, rules.invalid_fall);
    session.invalid_shown = moved_toward_state(
        session.invalid_shown,
        session.is_invalid(),
        invalid_fade,
        seconds,
    );
    hand_states_to_board_meshes(
        world,
        session.board_entity,
        session.regions_changing,
        session.invalid_shown,
    );
}

/// Settled regions and a valid board, as when no session plays.
pub fn settle_board_mesh_states(world: &mut World, session: &Session) {
    hand_states_to_board_meshes(world, session.board_entity, 0.0, 0.0);
}

fn hand_states_to_board_meshes(
    world: &mut World,
    board: Entity,
    regions_changing: f32,
    invalid_shown: f32,
) {
    set_placement_input(
        world,
        board,
        REGIONS_CHANGING_INPUT_CHANNEL,
        regions_changing,
    );
    set_placement_input(world, board, INVALID_INPUT_CHANNEL, invalid_shown);
}
