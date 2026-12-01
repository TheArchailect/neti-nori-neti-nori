//! The tiles still to place, stacked evenly over the scene's tile stacks, so a tile taken is the
//! top one of a highest stack and one given back lands on a lowest. Each is a placement of the
//! stacked tile prefab beneath its stack's node, showing the set the board shows.

mod stack_layout;

pub use stack_layout::lay_out_tile_stacks;

use altar_game_kit::{
    AssetReference, AssetRegistry, ComponentInspection, LocalTransform, MotionPlay, MotionValue,
    SceneEntityIdentifier, TransientEntity, instantiate_prefab, named_part, play_motion,
    stop_motions, tracing,
};
use bevy_ecs::prelude::{Entity, With, World};
use std::collections::BTreeSet;

use crate::authoring_contract::motion_interface::{
    LEVEL_RANDOM_MOTION_PARAMETER, ORDER_MOTION_PARAMETER, STACK_POSITION_MOTION_PARAMETER,
    START_OFFSET_MOTION_PARAMETER, TILES_BENEATH_MOTION_PARAMETER,
};
use crate::authoring_contract::prefab_interface::{
    STACKED_TILE_PREFAB, TILE_PART, report_missing_interface,
};
use crate::hashed_random::hashed_random;
use crate::play::PlayState;
use crate::session::{AwaitedMotion, Session};
use crate::settings::{BoardSettings, StackMotions, TileStack};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TilePresence {
    OnStack,
    /// Its leave still plays.
    Leaving,
    Gone,
}

pub struct StackedTile {
    pub entity: Entity,
    pub set: usize,
    pub changing_into_set: Option<usize>,
    pub presence: TilePresence,
}

/// The stack nodes and their tiles: dealt in turn onto each stack from the bottom up, so the tiles
/// on the stacks come before those gone.
#[derive(Default)]
pub struct TileStacks {
    pub stack_nodes: Vec<Entity>,
    pub tiles: Vec<StackedTile>,
    tile_prefab: AssetReference,
    /// Tiles whose set changed since the stacks were last followed, each with the set it showed.
    tiles_with_changed_set: Vec<(usize, usize)>,
}

impl TileStacks {
    /// The stack a tile is on, and how many tiles lie beneath it.
    pub fn stack_and_tiles_beneath(&self, tile: usize) -> (usize, usize) {
        let stack_count = self.stack_nodes.len().max(1);
        (tile % stack_count, tile / stack_count)
    }

    fn tiles_on_stacks(&self) -> usize {
        self.tiles
            .iter()
            .filter(|tile| tile.presence == TilePresence::OnStack)
            .count()
    }

    pub fn tile_count_on(&self, stack: usize) -> usize {
        self.tiles_on_stacks()
            .saturating_sub(stack)
            .div_ceil(self.stack_nodes.len().max(1))
    }

    fn show_set(&mut self, tile: usize, set: usize) {
        let Some(stacked_tile) = self.tiles.get_mut(tile) else {
            return;
        };
        if stacked_tile.set != set {
            self.tiles_with_changed_set.push((tile, stacked_tile.set));
            stacked_tile.set = set;
        }
    }

    /// Shows the set a tile changes into.
    pub fn reveal_changed_set(&mut self, tile: usize) {
        if let Some(set) = self
            .tiles
            .get(tile)
            .and_then(|stacked_tile| stacked_tile.changing_into_set)
        {
            self.show_set(tile, set);
        }
    }

    /// A tile's change ended: it shows its set if no marker revealed it.
    pub fn change_finished(&mut self, tile: usize) {
        self.reveal_changed_set(tile);
        if let Some(stacked_tile) = self.tiles.get_mut(tile) {
            stacked_tile.changing_into_set = None;
        }
    }

    pub fn leave_finished(&mut self, tile: usize) {
        if let Some(stacked_tile) = self.tiles.get_mut(tile) {
            stacked_tile.presence = TilePresence::Gone;
        }
    }

    pub fn clear(&mut self, world: &mut World) {
        for tile in self.tiles.drain(..) {
            let _ = world.try_despawn(tile.entity);
        }
        self.stack_nodes.clear();
        self.tiles_with_changed_set.clear();
    }
}

/// The inspector block's header: how many tiles are on the stack while a game plays.
pub fn inspect_tile_stack(world: &World, entity: Entity) -> ComponentInspection {
    let session = world
        .get_resource::<PlayState>()
        .and_then(|play| play.session.as_ref());
    let tile_count = session.and_then(|session| {
        let stack = session
            .tile_stacks
            .stack_nodes
            .iter()
            .position(|node| *node == entity)?;
        Some(session.tile_stacks.tile_count_on(stack))
    });
    let header_status = match tile_count {
        Some(1) => "1 tile".to_owned(),
        Some(count) => format!("{count} tiles"),
        None => String::new(),
    };
    ComponentInspection {
        header_status,
        ..ComponentInspection::default()
    }
}

/// The scene's tile stack nodes, always in the same order.
fn scene_stack_nodes(world: &mut World) -> Vec<Entity> {
    let mut stacks = world.query_filtered::<(&SceneEntityIdentifier, Entity), With<TileStack>>();
    let mut found: Vec<_> = stacks
        .iter(world)
        .map(|(identifier, node)| (*identifier, node))
        .collect();
    found.sort();
    found.into_iter().map(|(_, node)| node).collect()
}

fn spawn_stacked_tile(
    world: &mut World,
    tile_prefab: &AssetReference,
    stack_node: Entity,
) -> Entity {
    let path = match world.get_resource::<AssetRegistry>() {
        Some(registry) => registry.resolve(tile_prefab).clone(),
        None => tile_prefab.path.clone(),
    };
    let tile = instantiate_prefab(world, &path, LocalTransform::default(), Some(stack_node))
        .unwrap_or_else(|error| {
            tracing::error!(%error, %path, "a stacked tile did not spawn");
            world.spawn_empty().id()
        });
    world.entity_mut(tile).insert(TransientEntity);
    tile
}

/// Stacks the level's tiles on the scene's stacks, unless they lie there already.
pub fn fill_tile_stacks(world: &mut World, session: &mut Session, settings: &BoardSettings) {
    let stack_nodes = scene_stack_nodes(world);
    let tile_prefab = settings.stacked_tiles.tile_prefab.clone();
    if session.tile_stacks.stack_nodes == stack_nodes
        && session.tile_stacks.tile_prefab == tile_prefab
    {
        return;
    }
    session.tile_stacks.clear(world);
    let stacked_tile_motion = |motion: &AwaitedMotion| {
        matches!(
            motion,
            AwaitedMotion::StackedTileLeave | AwaitedMotion::StackedTileChange
        )
    };
    session
        .awaited_motions
        .retain(|_, (motion, _)| !stacked_tile_motion(motion));
    let tile_count = if stack_nodes.is_empty() || tile_prefab.is_empty() {
        0
    } else {
        session.level_tile_count()
    };
    for tile in 0..tile_count {
        let entity = spawn_stacked_tile(world, &tile_prefab, stack_nodes[tile % stack_nodes.len()]);
        let presence = if tile < session.tiles_left() {
            TilePresence::OnStack
        } else {
            TilePresence::Gone
        };
        let set = session.shown_set();
        session.tile_stacks.tiles.push(StackedTile {
            entity,
            set,
            changing_into_set: None,
            presence,
        });
    }
    session.tile_stacks.stack_nodes = stack_nodes;
    session.tile_stacks.tile_prefab = tile_prefab;
    if let Some(first) = session.tile_stacks.tiles.first() {
        report_missing_interface(world, first.entity, &STACKED_TILE_PREFAB);
    }
}

/// 0 to 1, a stacked tile's own for the level, another for each `draw`.
pub fn stacked_tile_level_random(session: &Session, tile: usize, draw: u64) -> f32 {
    hashed_random(session.puzzle.seed, ((tile as u64 + 1) << 32) | draw)
}

fn stack_motion_parameters(session: &Session, tile: usize) -> Vec<(String, MotionValue)> {
    let tile_stacks = &session.tile_stacks;
    let (stack, tiles_beneath) = tile_stacks.stack_and_tiles_beneath(tile);
    let share = |position: usize, count: usize| position as f32 / (count.max(2) - 1) as f32;
    let values = [
        (
            ORDER_MOTION_PARAMETER,
            share(tiles_beneath, tile_stacks.tile_count_on(stack)).min(1.0),
        ),
        (
            STACK_POSITION_MOTION_PARAMETER,
            share(stack, tile_stacks.stack_nodes.len()),
        ),
        (TILES_BENEATH_MOTION_PARAMETER, tiles_beneath as f32),
        (
            LEVEL_RANDOM_MOTION_PARAMETER,
            stacked_tile_level_random(session, tile, 0),
        ),
    ];
    values
        .into_iter()
        .map(|(name, value)| (name.to_owned(), MotionValue::from(value)))
        .collect()
}

/// Plays a stack motion on an entity of a tile, given `extra_parameters` too; whether there is one.
fn play_stack_motion(
    world: &mut World,
    session: &Session,
    entity: Entity,
    tile: usize,
    motion: &AssetReference,
    extra_parameters: Vec<(String, MotionValue)>,
) -> bool {
    if motion.is_empty() {
        return false;
    }
    let mut parameters = stack_motion_parameters(session, tile);
    parameters.extend(extra_parameters);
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
    true
}

/// The part a tile's change plays on, so it carries on as the tile beneath lands.
fn change_part_of(world: &World, session: &Session, tile: usize) -> Entity {
    let entity = session.tile_stacks.tiles[tile].entity;
    named_part(world, entity, TILE_PART).unwrap_or(entity)
}

/// Stops what a tile plays, as it comes or goes.
fn stop_stacked_tile_motions(world: &mut World, session: &mut Session, tile: usize) {
    let (entity, part) = (
        session.tile_stacks.tiles[tile].entity,
        change_part_of(world, session, tile),
    );
    for playing in [entity, part] {
        stop_motions(world, playing);
        session.awaited_motions.remove(&playing);
    }
    session.tile_stacks.tiles[tile].changing_into_set = None;
}

fn land_tile(world: &mut World, session: &mut Session, motions: &StackMotions, tile: usize) {
    stop_stacked_tile_motions(world, session, tile);
    let set = session.shown_set();
    let landing = &mut session.tile_stacks.tiles[tile];
    (landing.presence, landing.set) = (TilePresence::OnStack, set);
    let entity = landing.entity;
    play_stack_motion(world, session, entity, tile, &motions.land, Vec::new());
}

fn take_tile(world: &mut World, session: &mut Session, motions: &StackMotions, tile: usize) {
    stop_stacked_tile_motions(world, session, tile);
    let entity = session.tile_stacks.tiles[tile].entity;
    let leaves = play_stack_motion(world, session, entity, tile, &motions.leave, Vec::new());
    session.tile_stacks.tiles[tile].presence = if leaves {
        TilePresence::Leaving
    } else {
        TilePresence::Gone
    };
    if leaves {
        session
            .awaited_motions
            .insert(entity, (AwaitedMotion::StackedTileLeave, tile));
    }
}

/// Lands or takes tiles until as many are on the stacks as are left to place; the other tiles of
/// those stacks settle.
fn follow_tile_count(world: &mut World, session: &mut Session, motions: &StackMotions) {
    let on_stacks = session.tile_stacks.tiles_on_stacks();
    let wanted = session.tiles_left().min(session.tile_stacks.tiles.len());
    let changed_tiles = on_stacks.min(wanted)..on_stacks.max(wanted);
    for tile in changed_tiles.clone() {
        match wanted > on_stacks {
            true => land_tile(world, session, motions, tile),
            false => take_tile(world, session, motions, tile),
        }
    }
    let stirred_stacks: BTreeSet<usize> = changed_tiles
        .map(|tile| session.tile_stacks.stack_and_tiles_beneath(tile).0)
        .collect();
    for tile in 0..on_stacks.min(wanted) {
        if stirred_stacks.contains(&session.tile_stacks.stack_and_tiles_beneath(tile).0) {
            let entity = session.tile_stacks.tiles[tile].entity;
            play_stack_motion(world, session, entity, tile, &motions.settle, Vec::new());
        }
    }
}

/// Changes the tiles into the set the board shows or flips into; a change under way runs through.
fn follow_shown_set(world: &mut World, session: &mut Session, motions: &StackMotions) {
    let wanted_set = session.shown_set();
    for tile in 0..session.tile_stacks.tiles.len() {
        let stacked_tile = &session.tile_stacks.tiles[tile];
        let busy = stacked_tile.changing_into_set.is_some()
            || stacked_tile.presence == TilePresence::Leaving;
        if busy || stacked_tile.set == wanted_set {
            continue;
        }
        let part = change_part_of(world, session, tile);
        let on_stack = stacked_tile.presence == TilePresence::OnStack;
        if on_stack && play_stack_motion(world, session, part, tile, &motions.change, Vec::new()) {
            session.tile_stacks.tiles[tile].changing_into_set = Some(wanted_set);
            session
                .awaited_motions
                .insert(part, (AwaitedMotion::StackedTileChange, tile));
        } else {
            session.tile_stacks.show_set(tile, wanted_set);
        }
    }
}

/// Starts the shift of the tiles above each one whose new set is taller or lower: they lie at once
/// where they now belong (`stack_layout`) and the shift starts them where they lay.
fn follow_tile_heights(world: &mut World, session: &mut Session, settings: &BoardSettings) {
    let tile_height = |set: usize| {
        settings
            .sets
            .get(set)
            .map_or(0.0, |set| set.look.tile_height)
    };
    let stack_count = session.tile_stacks.stack_nodes.len().max(1);
    for (tile, set_before) in std::mem::take(&mut session.tile_stacks.tiles_with_changed_set) {
        let start_offset =
            tile_height(set_before) - tile_height(session.tile_stacks.tiles[tile].set);
        if start_offset == 0.0 {
            continue;
        }
        for above in (tile + stack_count..session.tile_stacks.tiles.len()).step_by(stack_count) {
            let stacked_tile = &session.tile_stacks.tiles[above];
            if stacked_tile.presence == TilePresence::Gone {
                break;
            }
            let entity = stacked_tile.entity;
            let extra = vec![(
                START_OFFSET_MOTION_PARAMETER.to_owned(),
                MotionValue::from(start_offset),
            )];
            play_stack_motion(
                world,
                session,
                entity,
                above,
                &settings.stack_motions.shift,
                extra,
            );
        }
    }
}

pub fn enter_tile_stacks(world: &mut World, session: &Session, settings: &BoardSettings) {
    for tile in 0..session.tile_stacks.tiles_on_stacks() {
        let entity = session.tile_stacks.tiles[tile].entity;
        play_stack_motion(
            world,
            session,
            entity,
            tile,
            &settings.stack_motions.enter,
            Vec::new(),
        );
    }
}

/// Follows the scene's stacks, the tiles left to place and the set the board shows.
pub fn follow_tile_stacks(world: &mut World, session: &mut Session, settings: &BoardSettings) {
    fill_tile_stacks(world, session, settings);
    follow_tile_count(world, session, &settings.stack_motions);
    follow_shown_set(world, session, &settings.stack_motions);
    follow_tile_heights(world, session, settings);
}
