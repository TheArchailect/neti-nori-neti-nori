//! The board flipping into the looks its cells should show, group by group on the set's beats, and
//! each cell revealing its new look.

mod flip_run;
mod flip_spreads;
mod reveal;

pub use flip_run::{FlipRun, flip_board, follow_flips, stop_flip_notes};
pub use reveal::{flip_finished, reveal_marker_reached};
