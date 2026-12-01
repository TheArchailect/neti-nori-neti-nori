//! What designers tune in the inspector, as components on the scene's nodes, gathered into the
//! settings the game plays by. The Board carries the rules and the board generator; each set of
//! the board's looks is a prefab placed beneath the Board, in order; the stacked tiles and their
//! motions sit on the Stacks node and the sounds on the Audio node.

mod audio_components;
mod board_rules;
mod set_components;
mod stack_components;
mod weather_components;

pub use audio_components::{BoardAudio, WeatherAudio};
pub use board_rules::BoardRules;
pub use set_components::{
    BoardCellTurn, CellMotions, FlipBeats, FlipSpread, SetEffects, SetLook, SetSound,
};
pub use stack_components::{StackMotions, StackedTileSettings, TileStack};
pub use weather_components::{LightningSettings, WeatherSettings};

use altar_game_kit::PlacementGenerator;
use bevy_ecs::hierarchy::Children;
use bevy_ecs::prelude::{Component, Entity, With, World};

/// One set as the game plays it.
#[derive(Clone, Debug, Default)]
pub struct SetSettings {
    pub look: SetLook,
    pub motions: CellMotions,
    pub effects: SetEffects,
    pub sound: SetSound,
}

#[derive(Clone, Debug, Default)]
pub struct BoardSettings {
    pub rules: BoardRules,
    pub sets: Vec<SetSettings>,
    pub board_audio: BoardAudio,
    pub stacked_tiles: StackedTileSettings,
    pub stack_motions: StackMotions,
}

/// The first `Found` in `root`'s subtree, `root` first: a set's components lie on its prefab's
/// own root, beneath the placement.
fn first_in_subtree<Found: Component + Clone>(world: &World, root: Entity) -> Option<Found> {
    let mut pending = vec![root];
    while let Some(entity) = pending.pop() {
        if let Some(found) = world.get::<Found>(entity) {
            return Some(found.clone());
        }
        pending.extend(
            world
                .get::<Children>(entity)
                .into_iter()
                .flat_map(|children| children.iter().rev()),
        );
    }
    None
}

/// The scene's one `Found`, or its default where there is none.
fn scene_component_or_default<Found: Component + Clone + Default>(world: &mut World) -> Found {
    let mut found = world.query::<&Found>();
    found.iter(world).next().cloned().unwrap_or_default()
}

/// The sets beneath the Board, in their order there.
fn sets_beneath(world: &World, board: Entity) -> Vec<SetSettings> {
    let children = world
        .get::<Children>(board)
        .into_iter()
        .flat_map(|children| children.iter());
    let set = |child: &Entity| {
        let look = first_in_subtree::<SetLook>(world, *child)?;
        let motions = first_in_subtree::<CellMotions>(world, *child).unwrap_or_default();
        let effects = first_in_subtree::<SetEffects>(world, *child).unwrap_or_default();
        let sound = first_in_subtree::<SetSound>(world, *child).unwrap_or_default();
        Some(SetSettings {
            look,
            motions,
            effects,
            sound,
        })
    };
    children.filter_map(set).collect()
}

/// The scene's Board, and the settings the game plays by.
pub fn board_and_settings(world: &mut World) -> Option<(Entity, BoardSettings)> {
    let mut boards = world.query_filtered::<(Entity, &BoardRules), With<PlacementGenerator>>();
    let (board, rules) = boards
        .iter(world)
        .next()
        .map(|(board, rules)| (board, rules.clone()))?;
    let settings = BoardSettings {
        rules,
        sets: sets_beneath(world, board),
        board_audio: scene_component_or_default(world),
        stacked_tiles: scene_component_or_default(world),
        stack_motions: scene_component_or_default(world),
    };
    Some((board, settings))
}
