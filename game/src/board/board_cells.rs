//! The board's cells as its generator placed them: each copy beneath the Board carries its column
//! and row.

use altar_game_kit::{GeneratedCopy, LocalTransform, WorldTransform};
use bevy_ecs::prelude::{ChildOf, Children, Entity, World};
use glam::Vec3;

use crate::authoring_contract::board_generator_interface::{COLUMN_ATTRIBUTE, ROW_ATTRIBUTE};

/// The copy on each cell, row by row, once the generator has placed them all.
pub fn cell_entities_of(world: &World, board: Entity, size: usize) -> Option<Vec<Entity>> {
    let mut cell_entities = vec![None; size * size];
    for child in world.get::<Children>(board)?.iter().copied() {
        let Some(copy) = world.get::<GeneratedCopy>(child) else {
            continue;
        };
        let attribute = |name: &str| {
            let found = copy
                .attributes
                .iter()
                .find(|(attribute_name, _)| attribute_name == name);
            found.and_then(|(_, values)| values.first().copied())
        };
        let (Some(column), Some(row)) = (attribute(COLUMN_ATTRIBUTE), attribute(ROW_ATTRIBUTE))
        else {
            continue;
        };
        let (column, row) = (column as usize, row as usize);
        if column < size && row < size {
            cell_entities[row * size + column] = Some(child);
        }
    }
    cell_entities.into_iter().collect()
}

/// Gives the board cells `cell_width` meters wide, keeping its place and turn as authored.
pub fn scale_board_to_cell_width(world: &mut World, board: Entity, cell_width: f32) {
    if let Some(mut transform) = world.get_mut::<LocalTransform>(board) {
        transform.scale = Vec3::splat(cell_width);
    }
}

/// How wide a cell stands in the world, including the scale of the board's parent.
pub fn cell_width(world: &World, board: Entity) -> f32 {
    let parent = world
        .get::<ChildOf>(board)
        .and_then(|child_of| world.get::<WorldTransform>(child_of.parent()));
    let parent_scale = parent.map_or(1.0, |parent| parent.affine.matrix3.x_axis.length());
    world
        .get::<LocalTransform>(board)
        .map_or(parent_scale, |transform| transform.scale.x * parent_scale)
}

/// Where a cell's copy stands in the board's frame.
pub fn cell_position(world: &World, copy: Entity) -> Vec3 {
    world
        .get::<LocalTransform>(copy)
        .map_or(Vec3::ZERO, |transform| transform.translation)
}

pub fn cell_world_position(world: &World, board: Entity, copy: Entity) -> Vec3 {
    let board_frame = world
        .get::<WorldTransform>(board)
        .map(|placed| placed.affine);
    let position = cell_position(world, copy);
    board_frame.map_or(position, |frame| frame.transform_point3(position))
}

/// The cell a world ray lands on: the copy nearest where it crosses the board's plane, within half
/// the spacing between cells.
pub fn cell_under_ray(
    world: &World,
    board: Entity,
    cell_entities: &[Entity],
    ray: (Vec3, Vec3),
) -> Option<usize> {
    let inverse = world.get::<WorldTransform>(board)?.affine.inverse();
    let (start, direction) = (
        inverse.transform_point3(ray.0),
        inverse.transform_vector3(ray.1),
    );
    if direction.y.abs() < 1e-5 {
        return None;
    }
    let hit = start + direction * (-start.y / direction.y);
    let positions: Vec<Vec3> = cell_entities
        .iter()
        .map(|copy| cell_position(world, *copy))
        .collect();
    let spacing = positions
        .get(1)
        .zip(positions.first())
        .map_or(1.0, |(second, first)| second.distance(*first));
    let distance = |cell: &usize| (positions[*cell] - hit).with_y(0.0).length();
    let nearest = (0..positions.len())
        .min_by(|first, second| distance(first).total_cmp(&distance(second)))?;
    (distance(&nearest) <= spacing * 0.5).then_some(nearest)
}
