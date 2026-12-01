//! What the game exchanges with the Board's placement generator: the board size it is given, the
//! column and row each generated copy carries, and the inputs its own meshes read.

/// The generator parameter giving the board's cells along each side.
pub const BOARD_SIZE_PARAMETER: &str = "board_size";
pub const COLUMN_ATTRIBUTE: &str = "column";
pub const ROW_ATTRIBUTE: &str = "row";
/// Placement input channels the Board's meshes read, 0 to 1: how far the board shows it is
/// invalid, and how far its regions are changing. They are channels 3 and 4 as the editor counts
/// them, clear of the channels the cells' parameters may take.
pub const INVALID_INPUT_CHANNEL: usize = 2;
pub const REGIONS_CHANGING_INPUT_CHANNEL: usize = 3;
