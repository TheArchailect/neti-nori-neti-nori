//! Where the stacked tiles lie and what they show: one on another as tall as their sets' tiles,
//! each turned and off its stack's middle by its own random, and as large as a board cell whatever
//! its stack node's scale. A tile lies at once where it belongs; its motions show how it gets there.

use altar_game_kit::{LocalTransform, PrefabValue, WorldTransform, set_prefab_parameter};
use bevy_ecs::prelude::{Entity, World};
use glam::{Quat, Vec3};

use super::{TilePresence, stacked_tile_level_random};
use crate::authoring_contract::prefab_interface::{
    LEVEL_RANDOM_PARAMETER, TILE_PARAMETER, TILE_SHOWN_PARAMETER,
};
use crate::board::board_cells::cell_width;
use crate::session::Session;
use crate::settings::{BoardSettings, StackedTileSettings};

/// The smallest node scale tiles are sized against.
const SMALLEST_NODE_SCALE: f32 = 1e-4;

/// A board cell's size in a stack node's own frame.
fn cell_size_in_node(world: &World, stack_node: Entity, cell_width: f32) -> Vec3 {
    let node_scale = world
        .get::<WorldTransform>(stack_node)
        .map_or(Vec3::ONE, |placed| {
            placed.affine.to_scale_rotation_translation().0
        });
    Vec3::splat(cell_width) / node_scale.max(Vec3::splat(SMALLEST_NODE_SCALE))
}

/// How a tile is turned and how far off its stack's middle it lies, in cells.
fn tile_lie(session: &Session, settings: &StackedTileSettings, tile: usize) -> (Quat, Vec3) {
    let either_way = |draw: u64| stacked_tile_level_random(session, tile, draw) * 2.0 - 1.0;
    let turn = Quat::from_rotation_y((either_way(1) * settings.largest_turn).to_radians());
    (
        turn,
        Vec3::new(either_way(2), 0.0, either_way(3)) * settings.largest_offset,
    )
}

fn show_stacked_tile(world: &mut World, session: &Session, settings: &BoardSettings, tile: usize) {
    let stacked_tile = &session.tile_stacks.tiles[tile];
    let set = settings.sets.get(stacked_tile.set);
    let parameters = [
        Some((
            TILE_SHOWN_PARAMETER,
            PrefabValue::Toggle(stacked_tile.presence != TilePresence::Gone),
        )),
        Some((
            LEVEL_RANDOM_PARAMETER,
            PrefabValue::Number(f64::from(stacked_tile_level_random(session, tile, 0))),
        )),
        set.map(|set| (TILE_PARAMETER, PrefabValue::Prefab(set.look.tile.clone()))),
    ];
    for (name, value) in parameters.into_iter().flatten() {
        let _ = set_prefab_parameter(world, stacked_tile.entity, name, value);
    }
}

pub fn lay_out_tile_stacks(world: &mut World, session: &Session, settings: &BoardSettings) {
    let cell_width = cell_width(world, session.board_entity);
    let stack_count = session.tile_stacks.stack_nodes.len();
    for stack in 0..stack_count {
        let cell_size =
            cell_size_in_node(world, session.tile_stacks.stack_nodes[stack], cell_width);
        let mut height = 0.0;
        for tile in (stack..session.tile_stacks.tiles.len()).step_by(stack_count) {
            let (rotation, offset) = tile_lie(session, &settings.stacked_tiles, tile);
            let translation = (offset + Vec3::Y * height) * cell_size;
            let transform = LocalTransform {
                translation,
                rotation,
                scale: cell_size,
            };
            if let Some(mut current) =
                world.get_mut::<LocalTransform>(session.tile_stacks.tiles[tile].entity)
            {
                *current = transform;
            }
            show_stacked_tile(world, session, settings, tile);
            let set = settings.sets.get(session.tile_stacks.tiles[tile].set);
            height += set.map_or(0.0, |set| set.look.tile_height);
        }
    }
}
