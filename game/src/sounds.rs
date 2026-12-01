//! The board's sounds. The Audio node picks each event's sound; the game gives it what only it
//! knows: the material of the set it is about, which way the board flips, and a flip note's place.

use altar_game_kit::{
    Sound, SoundInstance, SoundPlace, SoundPlay, SoundStop, SoundValue, play_sound, stop_sound,
};
use bevy_ecs::prelude::{Entity, World};

use crate::authoring_contract::sound_interface::{
    BACK_DIRECTION_LABEL, DIRECTION_SOUND_PARAMETER, FORWARD_DIRECTION_LABEL,
    MATERIAL_SOUND_PARAMETER, NOTE_SOUND_PARAMETER,
};
use crate::session::Session;
use crate::settings::BoardSettings;

type NamedSoundValue = (String, SoundValue);

fn named_sound_value(name: &str, value: SoundValue) -> NamedSoundValue {
    (name.to_owned(), value)
}

/// Plays `sound` on `entity` in the material of `set`, with `other_values`, after `delay` seconds.
fn play_in_set_material(
    world: &mut World,
    settings: &BoardSettings,
    sound: &Sound,
    entity: Entity,
    set: usize,
    other_values: Vec<NamedSoundValue>,
    delay: f32,
) -> Option<SoundInstance> {
    let material = settings
        .sets
        .get(set)
        .and_then(|set| set.sound.material.clone());
    let material = material.map(|material| named_sound_value(MATERIAL_SOUND_PARAMETER, material));
    let named = material.into_iter().chain(other_values).collect();
    play_sound(
        world,
        sound,
        SoundPlay {
            place: SoundPlace::On(entity),
            parameters: Vec::new(),
            named,
            delay,
        },
    )
}

/// In the material of the set the board shows.
pub fn play_board_sound(
    world: &mut World,
    session: &Session,
    settings: &BoardSettings,
    sound: &Sound,
) {
    play_in_set_material(
        world,
        settings,
        sound,
        session.board_entity,
        session.wanted_set(),
        Vec::new(),
        0.0,
    );
}

/// In the material of the set the cell shows.
pub fn play_cell_sound(
    world: &mut World,
    session: &Session,
    settings: &BoardSettings,
    sound: &Sound,
    cell: usize,
) {
    let (entity, set) = (session.cell_entities[cell], session.shown_looks[cell].set);
    play_in_set_material(world, settings, sound, entity, set, Vec::new(), 0.0);
}

pub fn play_cell_sound_without_material(
    world: &mut World,
    session: &Session,
    sound: &Sound,
    cell: usize,
) {
    let place = SoundPlace::On(session.cell_entities[cell]);
    play_sound(
        world,
        sound,
        SoundPlay {
            place,
            parameters: Vec::new(),
            named: Vec::new(),
            delay: 0.0,
        },
    );
}

fn direction_sound_value(flips_forward: bool) -> NamedSoundValue {
    let label = if flips_forward {
        FORWARD_DIRECTION_LABEL
    } else {
        BACK_DIRECTION_LABEL
    };
    named_sound_value(
        DIRECTION_SOUND_PARAMETER,
        SoundValue::Label(label.to_owned()),
    )
}

/// A group of cells flipping, in the material of `material_set`, after `delay` seconds. `share`
/// places the group in the flip from the first, 0, to the last, 1, and its note as far along the
/// audio project's notes.
pub fn play_flip_note(
    world: &mut World,
    session: &Session,
    settings: &BoardSettings,
    flips_forward: bool,
    material_set: usize,
    share: f32,
    delay: f32,
) -> Option<SoundInstance> {
    let values = vec![
        named_sound_value(NOTE_SOUND_PARAMETER, SoundValue::Share { share }),
        direction_sound_value(flips_forward),
    ];
    let flip = &settings.board_audio.flip;
    play_in_set_material(
        world,
        settings,
        flip,
        session.board_entity,
        material_set,
        values,
        delay,
    )
}

/// The board flipping into another set; the shift before it, if it still sounds, fades out.
pub fn play_shift_sound(
    world: &mut World,
    session: &mut Session,
    settings: &BoardSettings,
    flips_forward: bool,
    material_set: usize,
) {
    if let Some(previous) = session.shift_sound.take() {
        stop_sound(world, previous, SoundStop::FadeOut);
    }
    let values = vec![direction_sound_value(flips_forward)];
    let shift = &settings.board_audio.shift;
    session.shift_sound = play_in_set_material(
        world,
        settings,
        shift,
        session.board_entity,
        material_set,
        values,
        0.0,
    );
}
