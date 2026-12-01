//! Each cell's look through the cell prefab's parameters, every frame: the board cell and tile of
//! the set it shows, its region and hue, its own random, the board cell's state, the tile's
//! standing, and whether the tile and mark show. The board cell is turned as the set's stamp says.

use altar_game_kit::{
    AssetReference, LocalTransform, PrefabValue, named_part, set_prefab_parameter,
};
use bevy_ecs::prelude::World;

use crate::authoring_contract::prefab_interface::{
    BOARD_CELL_PARAMETER, BOARD_CELL_PART, BOARD_CELL_STATE_PARAMETER, LEVEL_RANDOM_PARAMETER,
    MARK_SHOWN_PARAMETER, REGION_HUE_PARAMETER, REGION_PARAMETER, TILE_PARAMETER,
    TILE_SHOWN_PARAMETER, TILE_STANDING_PARAMETER,
};
use crate::authoring_contract::shading_choices::TileStandingChoice;
use crate::session::{HUE_COUNT, Session};
use crate::settings::{BoardCellTurn, BoardSettings, SetSettings};

/// The item of `stamp`, read in rows of `stamp_width` and repeated across the board, at a cell.
fn stamp_item_at<Item>(
    stamp: &[Item],
    stamp_width: usize,
    (column, row): (usize, usize),
) -> Option<&Item> {
    let stamp_width = stamp_width.max(1);
    let stamp_rows = stamp.len().div_ceil(stamp_width).max(1);
    let index = (row % stamp_rows) * stamp_width + column % stamp_width;
    stamp.get(index % stamp.len().max(1))
}

fn stamped_board_cell(
    set: &SetSettings,
    column_and_row: (usize, usize),
) -> (Option<&AssetReference>, BoardCellTurn) {
    let look = &set.look;
    let turn = stamp_item_at(&look.board_cell_turns, look.stamp_width, column_and_row);
    (
        stamp_item_at(&look.board_cells, look.stamp_width, column_and_row),
        turn.copied().unwrap_or_default(),
    )
}

fn cell_parameters(
    session: &Session,
    settings: &BoardSettings,
    cell: usize,
    tiles_per_region: &[usize],
) -> Vec<(&'static str, PrefabValue)> {
    let look = session.shown_looks[cell];
    let tile_shown = session.cell_has_tile[cell] || session.tile_lifting[cell];
    let mark_shown =
        (session.cell_has_mark[cell] || session.mark_lifting[cell]) && !session.cell_has_tile[cell];
    let mut parameters = vec![
        (
            REGION_PARAMETER,
            PrefabValue::Number(f64::from(look.region)),
        ),
        (
            REGION_HUE_PARAMETER,
            PrefabValue::Number(look.hue as f64 / HUE_COUNT as f64),
        ),
        (
            LEVEL_RANDOM_PARAMETER,
            PrefabValue::Number(f64::from(session.cell_level_random(cell))),
        ),
        (
            BOARD_CELL_STATE_PARAMETER,
            PrefabValue::choice(&session.board_cell_state(tiles_per_region, cell)),
        ),
        (
            TILE_STANDING_PARAMETER,
            PrefabValue::choice(&TileStandingChoice::of(session.tile_standings[cell])),
        ),
        (TILE_SHOWN_PARAMETER, PrefabValue::Toggle(tile_shown)),
        (MARK_SHOWN_PARAMETER, PrefabValue::Toggle(mark_shown)),
    ];
    if let Some(set) = settings.sets.get(look.set) {
        let size = session.board_size();
        if let (Some(board_cell), _) = stamped_board_cell(set, (cell % size, cell / size)) {
            parameters.push((
                BOARD_CELL_PARAMETER,
                PrefabValue::Prefab(board_cell.clone()),
            ));
        }
        parameters.push((TILE_PARAMETER, PrefabValue::Prefab(set.look.tile.clone())));
    }
    parameters
}

pub fn show_cell_looks(world: &mut World, session: &Session, settings: &BoardSettings) {
    let tiles_per_region = session.board.tiles_per_region(&session.cell_has_tile);
    for cell in 0..session.cell_entities.len() {
        for (name, value) in cell_parameters(session, settings, cell, &tiles_per_region) {
            let _ = set_prefab_parameter(world, session.cell_entities[cell], name, value);
        }
        turn_board_cell(world, session, settings, cell);
    }
}

fn turn_board_cell(world: &mut World, session: &Session, settings: &BoardSettings, cell: usize) {
    let size = session.board_size();
    let set = settings.sets.get(session.shown_looks[cell].set);
    let turn = set.map_or(BoardCellTurn::default(), |set| {
        stamped_board_cell(set, (cell % size, cell / size)).1
    });
    let board_cell = named_part(world, session.cell_entities[cell], BOARD_CELL_PART);
    let Some(mut transform) =
        board_cell.and_then(|board_cell| world.get_mut::<LocalTransform>(board_cell))
    else {
        return;
    };
    let rotation = turn.rotation();
    if transform.rotation != rotation {
        transform.rotation = rotation;
    }
}
