//! The order a flip reaches the cells in from the tile just played, and the way each cell tips.

use std::f32::consts::TAU;

use glam::{Vec2, Vec3};

use crate::hashed_random::hashed_random;
use crate::settings::FlipSpread;

pub struct SpreadOrder {
    /// Each cell's place in the order, compared by the first number, then the second.
    pub order_keys: Vec<(f32, f32)>,
    /// The way each cell tips, flat on the board: x across columns, z down rows.
    pub tip_directions: Vec<Vec3>,
}

/// How `spread` reaches the cells of a board `size` cells wide from `from_cell`, its random choices
/// made from `seed`.
pub fn spread_order(spread: FlipSpread, size: usize, from_cell: usize, seed: u64) -> SpreadOrder {
    let position = |cell: usize| Vec2::new((cell % size) as f32, (cell / size) as f32);
    let origin = position(from_cell);
    let last_index = size.max(1) as f32 - 1.0;
    let away_from_origin =
        |cell: usize| (position(cell) - origin).try_normalize().unwrap_or(Vec2::X);
    let (order_keys, tip_directions): (Vec<(f32, f32)>, Vec<Vec2>) = (0..size * size)
        .map(|cell| {
            let offset = position(cell) - origin;
            match spread {
                FlipSpread::Radial => (
                    (offset.length_squared(), offset.y.atan2(offset.x)),
                    away_from_origin(cell),
                ),
                FlipSpread::Sweep | FlipSpread::Diagonal => {
                    let direction = sweep_direction(spread, origin, last_index);
                    (
                        (
                            position(cell).dot(direction),
                            offset.perp_dot(direction).abs(),
                        ),
                        direction,
                    )
                }
                FlipSpread::Clock if cell == from_cell => ((-1.0, 0.0), Vec2::X),
                FlipSpread::Clock => {
                    let start_angle = hashed_random(seed, 1) * TAU;
                    let winding = hashed_random(seed, 2).round() * 2.0 - 1.0;
                    let turned =
                        ((offset.y.atan2(offset.x) - start_angle) * winding).rem_euclid(TAU);
                    (
                        (turned, offset.length()),
                        offset.perp().normalize() * winding,
                    )
                }
                FlipSpread::Scatter if cell == from_cell => ((-1.0, 0.0), Vec2::X),
                FlipSpread::Scatter => (
                    (hashed_random(seed, 3 + cell as u64), 0.0),
                    away_from_origin(cell),
                ),
            }
        })
        .unzip();
    let tip_directions = tip_directions
        .into_iter()
        .map(|direction| Vec3::new(direction.x, 0.0, direction.y))
        .collect();
    SpreadOrder {
        order_keys,
        tip_directions,
    }
}

/// Away from the edge nearest `origin`, or for a diagonal, from the corner nearest it.
fn sweep_direction(spread: FlipSpread, origin: Vec2, last_index: f32) -> Vec2 {
    let from_low_side = |coordinate: f32| {
        if coordinate <= last_index / 2.0 {
            1.0
        } else {
            -1.0
        }
    };
    if spread == FlipSpread::Diagonal {
        return Vec2::new(from_low_side(origin.x), from_low_side(origin.y)).normalize();
    }
    let edges = [
        (origin.x, Vec2::X),
        (last_index - origin.x, Vec2::NEG_X),
        (origin.y, Vec2::Y),
        (last_index - origin.y, Vec2::NEG_Y),
    ];
    edges
        .into_iter()
        .min_by(|first, second| first.0.total_cmp(&second.0))
        .map_or(Vec2::X, |edge| edge.1)
}
