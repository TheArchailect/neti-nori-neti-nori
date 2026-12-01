//! The parameter names and labels the game gives its sounds, as the audio project names them. A
//! name or label a picked event lacks is logged once as the sound plays.

/// Every board sound's: the material of the set it is about, which a set's Set Sound picks.
pub const MATERIAL_SOUND_PARAMETER: &str = "Material";
/// A shift's and its flip notes': which way the board flips.
pub const DIRECTION_SOUND_PARAMETER: &str = "Direction";
/// Into the set after the one it shows.
pub const FORWARD_DIRECTION_LABEL: &str = "forward";
/// Into the set before.
pub const BACK_DIRECTION_LABEL: &str = "back";
/// A flip note's: its group's place in the flip, from the first, 0, to the last, 1.
pub const NOTE_SOUND_PARAMETER: &str = "Note";
/// Thunder's: how far its strike is, from the nearest, 0, to the farthest, 1.
pub const DISTANCE_SOUND_PARAMETER: &str = "Distance";
