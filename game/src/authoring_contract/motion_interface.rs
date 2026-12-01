//! The parameters the game gives the motion graphs it plays, and the markers it listens for.

/// 0 to 1: how far along its sequence a motion plays, outward across the board, through a flip's
/// groups, or up a stack.
pub const ORDER_MOTION_PARAMETER: &str = "order";
/// The axis a cell turns about as it flips outward.
pub const AXIS_MOTION_PARAMETER: &str = "axis";
/// 0 to 1 across the board.
pub const COLUMN_MOTION_PARAMETER: &str = "column";
pub const ROW_MOTION_PARAMETER: &str = "row";
/// 0 to 1, the cell's or stacked tile's own for the level.
pub const LEVEL_RANDOM_MOTION_PARAMETER: &str = "level_random";
/// 0 to 1 across the stacks.
pub const STACK_POSITION_MOTION_PARAMETER: &str = "stack_position";
pub const TILES_BENEATH_MOTION_PARAMETER: &str = "tiles_beneath";
/// How many cells above where it now lies a stacked tile starts its shift.
pub const START_OFFSET_MOTION_PARAMETER: &str = "start_offset";

/// A set's flip, and a stacked tile's change, show the new set from here.
pub const REVEAL_MARKER: &str = "reveal";
/// A cell's enter counts as finished from here, so play can start while it plays on.
pub const ENTERED_MARKER: &str = "entered";
