//! A flip of the board: its cells in even groups spread from the tile just played, one group a
//! beat, each beat with its note. Into the next set it flips outward with rising notes; into the
//! set before it flips back the way it came with falling notes. A flip always runs through, then
//! the board flips into what it should show by then.

use altar_game_kit::{FrameClock, SoundInstance, SoundStop, stop_sound};
use bevy_ecs::prelude::World;
use glam::Vec3;

use super::flip_spreads::spread_order;
use super::reveal::flip_cell;
use crate::hashed_random::hashed_random;
use crate::session::{AwaitedMotion, CellLook, Session};
use crate::settings::{BoardSettings, FlipBeats, FlipSpread};
use crate::sounds::{play_flip_note, play_shift_sound};

const SHORTEST_BEAT_INTERVAL: f32 = 0.01;

pub struct FlipRun {
    wanted_looks: Vec<CellLook>,
    group_of_cell: Vec<usize>,
    /// The way each cell tips as it flips outward, flat on the board.
    tip_direction_of_cell: Vec<Vec3>,
    /// The next group last.
    groups_to_come: Vec<usize>,
    group_count: usize,
    /// Whether the board flips outward into its next set, or back.
    flips_forward: bool,
    seconds_to_next_beat: f32,
    beat_interval: f32,
    note_sounds: Vec<SoundInstance>,
}

impl FlipRun {
    pub fn wanted_look(&self, cell: usize) -> CellLook {
        self.wanted_looks[cell]
    }

    /// The axis a cell turns about: across the way it tips, outward or back.
    pub fn axis(&self, cell: usize) -> Vec3 {
        let turn_sign = if self.flips_forward { 1.0 } else { -1.0 };
        Vec3::Y
            .cross(self.tip_direction_of_cell[cell])
            .normalize_or(Vec3::X)
            * turn_sign
    }

    /// How far from the tile played a cell's group lies, from 0 to 1.
    pub fn order(&self, cell: usize) -> f32 {
        self.group_share(self.group_of_cell[cell])
    }

    /// A group's place among the groups, from 0 to 1, which places its note among the notes too.
    fn group_share(&self, group: usize) -> f32 {
        group as f32 / (self.group_count.max(2) - 1) as f32
    }
}

/// The cells in `group_count` even groups, in the order of their keys.
fn even_groups(order_keys: &[(f32, f32)], group_count: usize) -> Vec<usize> {
    let mut cells: Vec<usize> = (0..order_keys.len()).collect();
    cells.sort_by(|first, second| {
        let (first, second) = (order_keys[*first], order_keys[*second]);
        first
            .0
            .total_cmp(&second.0)
            .then(first.1.total_cmp(&second.1))
    });
    let mut group_of_cell = vec![0; cells.len()];
    for (rank, cell) in cells.iter().enumerate() {
        group_of_cell[*cell] = rank * group_count / cells.len();
    }
    group_of_cell
}

/// A flip into the looks the cells should show, on the beats of the wanted set and in one of its
/// spreads, picked for this flip of the level.
fn flip_run_now(session: &Session, settings: &BoardSettings) -> FlipRun {
    let set = settings.sets.get(session.wanted_set());
    let beats = set.map_or_else(FlipBeats::default, |set| set.look.flip_beats.clone());
    let group_count = beats.count.max(1);
    let spreads = set.map_or(&[][..], |set| &set.look.flip_spreads);
    let seed = session.puzzle.seed ^ ((session.domino_set.len() as u64 + 1) << 40);
    let picked = (hashed_random(seed, 0) * spreads.len() as f32) as usize;
    let spread = spreads.get(picked).copied().unwrap_or(FlipSpread::Radial);
    let order = spread_order(spread, session.board_size(), session.last_change_cell, seed);
    let flips_forward = session.domino_set.len() >= session.shown_domino_count;
    FlipRun {
        wanted_looks: (0..session.cell_entities.len())
            .map(|cell| session.wanted_look(cell))
            .collect(),
        group_of_cell: even_groups(&order.order_keys, group_count),
        tip_direction_of_cell: order.tip_directions,
        groups_to_come: if flips_forward {
            (0..group_count).rev().collect()
        } else {
            (0..group_count).collect()
        },
        group_count,
        flips_forward,
        seconds_to_next_beat: 0.0,
        beat_interval: beats.interval.max(SHORTEST_BEAT_INTERVAL),
        note_sounds: Vec::new(),
    }
}

/// Starts a flip with its sounds, in the material of the set leaving, or when flipping back, of the
/// set returned to, so it sounds as it did on the way.
fn begin_flip_run(world: &mut World, session: &mut Session, settings: &BoardSettings) {
    let mut run = flip_run_now(session, settings);
    let material_set = match run.flips_forward {
        true => session.shown_set(),
        false => session.wanted_set(),
    };
    session.shown_domino_count = session.domino_set.len();
    play_shift_sound(world, session, settings, run.flips_forward, material_set);
    for (beat, group) in run.groups_to_come.clone().into_iter().rev().enumerate() {
        let (share, delay) = (run.group_share(group), beat as f32 * run.beat_interval);
        let note = play_flip_note(
            world,
            session,
            settings,
            run.flips_forward,
            material_set,
            share,
            delay,
        );
        run.note_sounds.extend(note);
    }
    session.flip_run = Some(run);
    flip_due_groups(world, session, settings, 0.0);
}

pub fn stop_flip_notes(world: &mut World, session: &mut Session) {
    let run = session.flip_run.take();
    for note in run.into_iter().flat_map(|run| run.note_sounds) {
        stop_sound(world, note, SoundStop::Now);
    }
}

/// The looks the cells should show changed, by the tile at `changed_cell`: the board flips into
/// them now, or once the flip under way is through.
pub fn flip_board(
    world: &mut World,
    session: &mut Session,
    settings: &BoardSettings,
    changed_cell: usize,
) {
    session.last_change_cell = changed_cell;
    if session.flip_run.is_none() && session.shows_outdated_looks() {
        begin_flip_run(world, session, settings);
    }
}

/// Flips the groups whose beats have come, and once the last cell has landed, flips the board into
/// what it should show by then.
pub fn follow_flips(world: &mut World, session: &mut Session, settings: &BoardSettings) {
    let seconds = world
        .get_resource::<FrameClock>()
        .map_or(0.0, |clock| clock.delta_seconds);
    flip_due_groups(world, session, settings, seconds);
    let landing = session
        .awaited_motions
        .values()
        .any(|(motion, _)| *motion == AwaitedMotion::Flip);
    if landing
        || session
            .flip_run
            .as_ref()
            .is_none_or(|run| !run.groups_to_come.is_empty())
    {
        return;
    }
    session.flip_run = None;
    if session.shows_outdated_looks() {
        begin_flip_run(world, session, settings);
    }
}

fn flip_due_groups(
    world: &mut World,
    session: &mut Session,
    settings: &BoardSettings,
    seconds: f32,
) {
    let Some(run) = session.flip_run.as_mut() else {
        return;
    };
    run.seconds_to_next_beat -= seconds;
    while let Some(run) = session
        .flip_run
        .as_mut()
        .filter(|run| run.seconds_to_next_beat <= 0.0)
    {
        let Some(group) = run.groups_to_come.pop() else {
            return;
        };
        run.seconds_to_next_beat += run.beat_interval;
        let cells: Vec<usize> = (0..run.group_of_cell.len())
            .filter(|cell| run.group_of_cell[*cell] == group)
            .collect();
        for cell in cells {
            flip_cell(world, session, settings, cell);
        }
    }
}
