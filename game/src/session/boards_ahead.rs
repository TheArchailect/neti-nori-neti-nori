//! Boards drawn ahead of need on a thread of their own: those the next tile placed or lifted can
//! bring up, drawn while the player thinks. A board depends only on its puzzle and dominoes, so one
//! not ready yet is drawn on the spot and comes out the same.

use std::collections::BTreeMap;
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::thread::Builder;

use altar_game_kit::tracing;
use neti_nori_puzzle_rules::{Board, Domino, Puzzle};

/// A position whose next boards are wanted.
struct WantedBoards {
    puzzle: Arc<Puzzle>,
    cell_has_tile: Vec<bool>,
    domino_set: Vec<Domino>,
}

#[derive(Default)]
struct DrawingState {
    /// The newest position whose next boards are wanted, until the thread takes it.
    wanted: Option<WantedBoards>,
    /// The puzzle the drawn boards belong to.
    puzzle: Option<Arc<Puzzle>>,
    drawn_boards: BTreeMap<Vec<Domino>, Board>,
    ended: bool,
}

impl DrawingState {
    fn belongs_to(&self, puzzle: &Arc<Puzzle>) -> bool {
        self.puzzle
            .as_ref()
            .is_some_and(|held| Arc::ptr_eq(held, puzzle))
    }
}

#[derive(Default)]
struct SharedDrawing {
    state: Mutex<DrawingState>,
    changed: Condvar,
}

impl SharedDrawing {
    fn lock(&self) -> MutexGuard<'_, DrawingState> {
        self.state
            .lock()
            .expect("nothing panics while the drawing state is held")
    }

    /// Waits for the next boards wanted; none once the session has ended.
    fn next_wanted(&self) -> Option<WantedBoards> {
        let mut state = self.lock();
        loop {
            if state.ended {
                return None;
            }
            if let Some(wanted) = state.wanted.take() {
                return Some(wanted);
            }
            state = self
                .changed
                .wait(state)
                .expect("nothing panics while the drawing state is held");
        }
    }

    /// Draws the boards a position can bring up next, until another position's are wanted.
    fn draw_next_boards(&self, wanted: &WantedBoards) {
        let domino_sets = wanted
            .puzzle
            .next_domino_sets(&wanted.cell_has_tile, &wanted.domino_set);
        let mut state = self.lock();
        if state.belongs_to(&wanted.puzzle) {
            state
                .drawn_boards
                .retain(|domino_set, _| domino_sets.contains(domino_set));
        }
        drop(state);
        for domino_set in domino_sets {
            let state = self.lock();
            if state.ended || state.wanted.is_some() || !state.belongs_to(&wanted.puzzle) {
                return;
            }
            if state.drawn_boards.contains_key(&domino_set) {
                continue;
            }
            drop(state);
            let board = wanted.puzzle.board_for_domino_set(&domino_set);
            let mut state = self.lock();
            if state.belongs_to(&wanted.puzzle) {
                state.drawn_boards.insert(domino_set, board);
            }
        }
    }

    fn run(&self) {
        while let Some(wanted) = self.next_wanted() {
            self.draw_next_boards(&wanted);
        }
    }
}

/// The session's drawing thread, which ends with the session.
pub struct BoardsAhead {
    shared: Arc<SharedDrawing>,
}

impl BoardsAhead {
    /// Where the thread cannot start, every board is drawn on the spot as it is wanted.
    pub fn start() -> Self {
        let shared = Arc::new(SharedDrawing::default());
        let drawing = shared.clone();
        if let Err(error) = Builder::new()
            .name("boards ahead".to_owned())
            .spawn(move || drawing.run())
        {
            tracing::warn!(%error, "no thread draws boards ahead; each is drawn as it is wanted");
        }
        Self { shared }
    }

    /// Asks for the boards a position can bring up next, in place of those of the position before.
    pub fn want_next_boards(
        &self,
        puzzle: &Arc<Puzzle>,
        cell_has_tile: &[bool],
        domino_set: &[Domino],
    ) {
        let mut state = self.shared.lock();
        if !state.belongs_to(puzzle) {
            state.puzzle = Some(puzzle.clone());
            state.drawn_boards.clear();
        }
        let (cell_has_tile, domino_set) = (cell_has_tile.to_vec(), domino_set.to_vec());
        state.wanted = Some(WantedBoards {
            puzzle: puzzle.clone(),
            cell_has_tile,
            domino_set,
        });
        drop(state);
        self.shared.changed.notify_one();
    }

    /// Drawn now where it is not ready.
    pub fn board_for_domino_set(&self, puzzle: &Arc<Puzzle>, domino_set: &[Domino]) -> Board {
        let state = self.shared.lock();
        let ready = state
            .belongs_to(puzzle)
            .then(|| state.drawn_boards.get(domino_set).cloned())
            .flatten();
        drop(state);
        ready.unwrap_or_else(|| puzzle.board_for_domino_set(domino_set))
    }
}

impl Drop for BoardsAhead {
    fn drop(&mut self) {
        self.shared.lock().ended = true;
        self.shared.changed.notify_one();
    }
}
