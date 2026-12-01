//! The parts and parameters the game needs of the cell prefab and the stacked tile prefab. Once
//! one is placed, whatever it lacks is reported.

use altar_game_kit::{PrefabParameter, named_part, parameters_of, prefab_root, tracing};
use bevy_ecs::prelude::{Entity, World};

/// The floor piece of a cell: hover plays on it, and its set's stamp turns it.
pub const BOARD_CELL_PART: &str = "BoardCell";
/// Place, lift and domino play on it, and a stacked tile's change.
pub const TILE_PART: &str = "Tile";
/// The player's mark, lying on the board cell and hovering with it.
pub const MARK_PART: &str = "Mark";

pub const BOARD_CELL_PARAMETER: &str = "board_cell";
pub const TILE_PARAMETER: &str = "tile";
/// The board cell's `BoardCellState`, for its materials.
pub const BOARD_CELL_STATE_PARAMETER: &str = "board_cell_state";
/// The tile's `TileStanding`, for its materials.
pub const TILE_STANDING_PARAMETER: &str = "tile_standing";
pub const REGION_PARAMETER: &str = "region";
/// The region's hue, a whole turn from 0 to 1.
pub const REGION_HUE_PARAMETER: &str = "region_hue";
/// 0 to 1, the cell's or stacked tile's own for the level.
pub const LEVEL_RANDOM_PARAMETER: &str = "level_random";
pub const TILE_SHOWN_PARAMETER: &str = "tile_shown";
pub const MARK_SHOWN_PARAMETER: &str = "mark_shown";

pub struct PrefabInterface {
    description: &'static str,
    /// Each parameter's name and value kind.
    parameters: &'static [(&'static str, &'static str)],
    parts: &'static [&'static str],
}

pub const CELL_PREFAB: PrefabInterface = PrefabInterface {
    description: "the cell prefab",
    parameters: &[
        (BOARD_CELL_PARAMETER, "prefab"),
        (TILE_PARAMETER, "prefab"),
        (BOARD_CELL_STATE_PARAMETER, "number"),
        (TILE_STANDING_PARAMETER, "number"),
        (REGION_PARAMETER, "number"),
        (REGION_HUE_PARAMETER, "number"),
        (LEVEL_RANDOM_PARAMETER, "number"),
        (TILE_SHOWN_PARAMETER, "toggle"),
        (MARK_SHOWN_PARAMETER, "toggle"),
    ],
    parts: &[BOARD_CELL_PART, TILE_PART, MARK_PART],
};

pub const STACKED_TILE_PREFAB: PrefabInterface = PrefabInterface {
    description: "the stacked tile prefab",
    parameters: &[
        (TILE_PARAMETER, "prefab"),
        (LEVEL_RANDOM_PARAMETER, "number"),
        (TILE_SHOWN_PARAMETER, "toggle"),
    ],
    parts: &[TILE_PART],
};

/// What the prefab placed as `copy` lacks, a sentence each.
fn missing_from(world: &World, copy: Entity, interface: &PrefabInterface) -> Vec<String> {
    let root = prefab_root(world, copy);
    let exposed: Vec<(String, &str)> = (parameters_of(world, root).into_iter())
        .filter_map(|(entity, name)| {
            Some((name, world.get::<PrefabParameter>(entity)?.value.kind()))
        })
        .collect();
    let mut problems = Vec::new();
    for (name, kind) in interface.parameters {
        if !exposed
            .iter()
            .any(|(exposed_name, exposed_kind)| exposed_name == name && exposed_kind == kind)
        {
            problems.push(format!("no {kind} parameter `{name}`"));
        }
    }
    for part in interface.parts {
        if named_part(world, root, part).is_none() {
            problems.push(format!("no part `{part}`"));
        }
    }
    problems
}

pub fn report_missing_interface(world: &World, copy: Entity, interface: &PrefabInterface) {
    for problem in missing_from(world, copy, interface) {
        tracing::error!(%problem, "{} does not fit the game", interface.description);
    }
}
