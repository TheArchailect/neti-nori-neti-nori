//! One play session: the level's puzzle, the tiles placed, the board they bring up, and what each
//! cell shows. The cells are the board generator's copies; the session decides what happens to them.

mod boards_ahead;
mod levels;

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use altar_game_kit::{
    AssetReference, GeometryValue, SoundInstance, clear_spread, set_generator_parameter,
};
use bevy_ecs::prelude::{Entity, World};
use neti_nori_puzzle_rules::{Board, Domino, Puzzle, TileStanding, legal_dominoes, tile_standings};

use crate::authoring_contract::board_generator_interface::BOARD_SIZE_PARAMETER;
use crate::authoring_contract::shading_choices::BoardCellState;
use crate::board::board_mesh_states::settle_board_mesh_states;
use crate::flips::{FlipRun, stop_flip_notes};
use crate::hashed_random::hashed_random;
use crate::settings::BoardSettings;
use crate::tile_stacks::TileStacks;
use boards_ahead::BoardsAhead;
use levels::{new_run_seed, puzzle_of_level};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// The generator places the board's cells.
    Placing,
    /// The cells stand and show their looks, also while the game is paused, as it is until it
    /// starts, so what they show is loaded by then. They enter once it runs.
    Placed,
    Entering,
    Playing,
    Completing,
    Dissolving,
    /// The board is gone; the next level begins.
    Dissolved,
}

/// The hues regions take, round the whole ring.
pub const HUE_COUNT: usize = 360;

/// What a cell shows: the set its board cell and tile are of, its region and that region's hue.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CellLook {
    pub set: usize,
    pub region: u16,
    pub hue: usize,
}

/// A motion the session waits for, kept with the cell or stacked tile it plays for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AwaitedMotion {
    Enter,
    Flip,
    TileLift,
    MarkLift,
    Complete,
    StackedTileLeave,
    StackedTileChange,
}

pub struct TileChange {
    pub standings_before: Vec<TileStanding>,
    pub board_redrawn: bool,
}

pub struct Session {
    pub board_entity: Entity,
    pub level: usize,
    /// Picks which puzzles this run's levels play.
    pub run_seed: u64,
    pub puzzle: Arc<Puzzle>,
    pub board: Board,
    /// Each region's hue, out of `HUE_COUNT`.
    pub region_hues: Vec<usize>,
    boards_ahead: BoardsAhead,
    pub domino_set: Vec<Domino>,
    pub cell_has_tile: Vec<bool>,
    /// The player's own notes, which stay put as the board changes.
    pub cell_has_mark: Vec<bool>,
    pub tile_standings: Vec<TileStanding>,
    pub phase: Phase,
    pub hovered_cell: Option<usize>,
    /// The hover the hovered cell's board cell and mark play.
    pub hover_motion: AssetReference,
    /// The tile standing on the hovered cell, and the tile hover it plays.
    pub hovered_tile: Option<(Entity, AssetReference)>,
    /// What each cell shows now; its flip's reveal changes it.
    pub shown_looks: Vec<CellLook>,
    pub look_revealed: Vec<bool>,
    /// The cell whose tile changed the board last, which its flips spread from.
    pub last_change_cell: usize,
    /// How many dominoes the board shows, or flips into showing.
    pub shown_domino_count: usize,
    pub flip_run: Option<FlipRun>,
    /// Sets whose flip has no reveal marker, each logged once.
    pub sets_without_reveal_marker: BTreeSet<usize>,
    pub set_count: usize,
    /// The board generator's copy on each cell, once placed.
    pub cell_entities: Vec<Entity>,
    /// By the entity playing them.
    pub awaited_motions: HashMap<Entity, (AwaitedMotion, usize)>,
    /// Tiles whose lift still plays, so they show until it ends.
    pub tile_lifting: Vec<bool>,
    pub mark_lifting: Vec<bool>,
    pub last_placed_cell: Option<usize>,
    pub tile_stacks: TileStacks,
    /// 0 to 1 (`board_mesh_states`).
    pub regions_changing: f32,
    /// 0 to 1 (`board_mesh_states`).
    pub invalid_shown: f32,
    pub shift_sound: Option<SoundInstance>,
}

impl Session {
    pub fn start(world: &mut World, board_entity: Entity, settings: &BoardSettings) -> Self {
        let empty_board = Board {
            size: 0,
            region_of_cell: Vec::new(),
        };
        let no_puzzle = Puzzle {
            size: 0,
            seed: 0,
            answer: Vec::new(),
            first_board: empty_board.clone(),
            final_board: empty_board.clone(),
        };
        let mut session = Self {
            board_entity,
            level: 0,
            run_seed: new_run_seed(),
            puzzle: Arc::new(no_puzzle),
            board: empty_board,
            region_hues: Vec::new(),
            boards_ahead: BoardsAhead::start(),
            domino_set: Vec::new(),
            cell_has_tile: Vec::new(),
            cell_has_mark: Vec::new(),
            tile_standings: Vec::new(),
            phase: Phase::Placing,
            hovered_cell: None,
            hover_motion: AssetReference::default(),
            hovered_tile: None,
            shown_looks: Vec::new(),
            look_revealed: Vec::new(),
            last_change_cell: 0,
            shown_domino_count: 0,
            flip_run: None,
            sets_without_reveal_marker: BTreeSet::new(),
            set_count: settings.sets.len().max(1),
            cell_entities: Vec::new(),
            awaited_motions: HashMap::new(),
            tile_lifting: Vec::new(),
            mark_lifting: Vec::new(),
            last_placed_cell: None,
            tile_stacks: TileStacks::default(),
            regions_changing: 1.0,
            invalid_shown: 0.0,
            shift_sound: None,
        };
        session.begin_level(world, settings, 0);
        session
    }

    pub fn board_size(&self) -> usize {
        self.puzzle.size
    }

    /// The set the board should show: one further for each domino on it.
    pub fn wanted_set(&self) -> usize {
        self.domino_set.len() % self.set_count
    }

    /// The set the board shows, or flips into.
    pub fn shown_set(&self) -> usize {
        self.shown_domino_count % self.set_count
    }

    fn take_board(&mut self, board: Board) {
        self.region_hues = self
            .puzzle
            .region_colours(&board, &self.domino_set, HUE_COUNT);
        self.board = board;
    }

    pub fn wanted_look(&self, cell: usize) -> CellLook {
        let region = self.board.region_of_cell[cell];
        CellLook {
            set: self.wanted_set(),
            region,
            hue: self.region_hues[region as usize],
        }
    }

    /// The tile's standing where it is wrong or paired, else how full the cell's region is.
    pub fn board_cell_state(&self, tiles_per_region: &[usize], cell: usize) -> BoardCellState {
        match self.tile_standings[cell] {
            TileStanding::TouchingTooMany => return BoardCellState::Invalid,
            TileStanding::InDomino { .. } => return BoardCellState::Domino,
            TileStanding::NoTile | TileStanding::Alone => {}
        }
        match tiles_per_region[self.board.region_of_cell[cell] as usize] {
            2 => BoardCellState::RegionFilled,
            count if count > 2 => BoardCellState::RegionOverfilled,
            _ => BoardCellState::Default,
        }
    }

    /// Whether a tile is touching too many or a region holds more than two tiles.
    pub fn is_invalid(&self) -> bool {
        let overfilled = self
            .board
            .tiles_per_region(&self.cell_has_tile)
            .into_iter()
            .any(|count| count > 2);
        overfilled || self.tile_standings.contains(&TileStanding::TouchingTooMany)
    }

    /// 0 to 1, the cell's own for this level.
    pub fn cell_level_random(&self, cell: usize) -> f32 {
        hashed_random(self.puzzle.seed, cell as u64)
    }

    /// Takes the level's puzzle and asks the generator for its board. The board before stays,
    /// dissolved, until the new one is placed.
    pub fn begin_level(&mut self, world: &mut World, settings: &BoardSettings, level: usize) {
        self.tile_stacks.clear(world);
        self.set_count = settings.sets.len().max(1);
        self.level = level;
        self.puzzle = Arc::new(puzzle_of_level(
            settings.rules.first_board_size,
            self.run_seed,
            level,
        ));
        let size = self.puzzle.size;
        self.cell_has_tile = vec![false; size * size];
        self.cell_has_mark = vec![false; size * size];
        self.tile_lifting = vec![false; size * size];
        self.mark_lifting = vec![false; size * size];
        self.tile_standings = tile_standings(size, &self.cell_has_tile);
        self.domino_set = Vec::new();
        self.last_placed_cell = None;
        self.take_board(self.puzzle.board_for_domino_set(&self.domino_set));
        self.boards_ahead
            .want_next_boards(&self.puzzle, &self.cell_has_tile, &self.domino_set);
        self.shown_looks = (0..size * size)
            .map(|cell| self.wanted_look(cell))
            .collect();
        self.look_revealed = vec![true; size * size];
        self.shown_domino_count = 0;
        stop_flip_notes(world, self);
        self.cell_entities.clear();
        self.awaited_motions.clear();
        self.phase = Phase::Placing;
        set_generator_parameter(
            world,
            self.board_entity,
            BOARD_SIZE_PARAMETER,
            GeometryValue::Number(size as f64),
        );
    }

    pub fn end(mut self, world: &mut World) {
        clear_spread(world, self.board_entity);
        self.tile_stacks.clear(world);
        settle_board_mesh_states(world, &self);
    }

    pub fn shows_outdated_looks(&self) -> bool {
        (0..self.shown_looks.len()).any(|cell| self.shown_looks[cell] != self.wanted_look(cell))
    }

    pub fn is_flipping(&self) -> bool {
        self.flip_run.is_some()
    }

    /// The level's tiles: the answer's.
    pub fn level_tile_count(&self) -> usize {
        self.puzzle.answer.len() * 2
    }

    /// The tiles not yet on the board, so a player never has more down than the answer.
    pub fn tiles_left(&self) -> usize {
        let placed = self
            .cell_has_tile
            .iter()
            .filter(|has_tile| **has_tile)
            .count();
        self.level_tile_count().saturating_sub(placed)
    }

    /// Places or lifts a tile; none when no tile is left to place. Only a legal position whose
    /// dominoes differ from the last legal one redraws the board: a tile touching too many changes
    /// only its cells' looks, and lifting it again changes nothing.
    pub fn place_or_lift_tile(&mut self, cell: usize) -> Option<TileChange> {
        if !self.cell_has_tile[cell] && self.tiles_left() == 0 {
            return None;
        }
        self.cell_has_tile[cell] = !self.cell_has_tile[cell];
        if self.cell_has_tile[cell] {
            self.last_placed_cell = Some(cell);
        }
        let standings_after = tile_standings(self.board_size(), &self.cell_has_tile);
        let standings_before = std::mem::replace(&mut self.tile_standings, standings_after);
        let legal = legal_dominoes(self.board_size(), &self.cell_has_tile);
        let changed = legal.filter(|dominoes| *dominoes != self.domino_set);
        let board_redrawn = changed.is_some();
        if let Some(dominoes) = changed {
            self.domino_set = dominoes;
            let board = self
                .boards_ahead
                .board_for_domino_set(&self.puzzle, &self.domino_set);
            self.take_board(board);
        }
        self.boards_ahead
            .want_next_boards(&self.puzzle, &self.cell_has_tile, &self.domino_set);
        Some(TileChange {
            standings_before,
            board_redrawn,
        })
    }

    pub fn toggle_mark(&mut self, cell: usize) {
        self.cell_has_mark[cell] = !self.cell_has_mark[cell];
    }
}
