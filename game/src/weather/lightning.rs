//! Lightning: a strike flashes a spot light and lifts the camera's exposure in a few quick pulses,
//! nearer strikes brighter, and its thunder follows as long after as sound takes to arrive.

use altar_game_kit::{
    Camera, SceneEntityIdentifier, SoundPlace, SoundPlay, SoundValue, SpotLight,
    find_entity_by_identifier, play_sound,
};
use bevy_ecs::prelude::{Entity, World};

use crate::authoring_contract::sound_interface::DISTANCE_SOUND_PARAMETER;
use crate::hashed_random::hashed_random;
use crate::settings::{LightningSettings, WeatherAudio};

/// In meters per second.
const SPEED_OF_SOUND: f32 = 343.0;
/// How quickly a pulse dies away, in seconds.
const PULSE_FADE_SECONDS: f32 = 0.06;
/// A strike's pulses start within this many seconds of it.
const PULSES_START_WITHIN_SECONDS: f32 = 0.35;
/// Until its last pulse has died away.
const STRIKE_SECONDS: f32 = PULSES_START_WITHIN_SECONDS + PULSE_FADE_SECONDS * 8.0;
/// The farthest strike's brightness as a share of the nearest's.
const FARTHEST_BRIGHTNESS: f32 = 0.25;

struct Strike {
    age_seconds: f32,
    brightness: f32,
    /// Each pulse's start in seconds and its strength.
    pulses: Vec<(f32, f32)>,
}

impl Strike {
    /// 0 to 1.
    fn brightness_now(&self) -> f32 {
        let started = self
            .pulses
            .iter()
            .filter(|(start, _)| self.age_seconds >= *start);
        let pulse_levels = started.map(|(start, strength)| {
            strength * (-(self.age_seconds - start) / PULSE_FADE_SECONDS).exp()
        });
        self.brightness * pulse_levels.fold(0.0, f32::max)
    }
}

#[derive(Default)]
pub struct Lightning {
    /// Decided once the weather is severe enough.
    seconds_to_next_strike: Option<f32>,
    strike: Option<Strike>,
    strike_requested: bool,
    authored_camera_exposure: Option<f32>,
    random_draws: u64,
}

impl Lightning {
    pub fn strike_next_frame(&mut self) {
        self.strike_requested = true;
    }

    fn next_random(&mut self) -> f32 {
        self.random_draws += 1;
        hashed_random(0, self.random_draws)
    }

    /// `growth` is how far the weather is from where lightning begins to the severest, 0 to 1.
    fn seconds_to_strike_after(&mut self, settings: &LightningSettings, growth: f32) -> f32 {
        let mean = settings.rarest_interval
            + (settings.soonest_interval - settings.rarest_interval) * growth;
        mean.max(1.0) * (0.5 + self.next_random())
    }

    /// One strong pulse and up to three after it; `distance` is 0 to 1.
    fn new_strike(&mut self, distance: f32) -> Strike {
        let later_pulse_count = (self.next_random() * 4.0) as usize;
        let mut pulses = vec![(0.0, 1.0)];
        for _ in 0..later_pulse_count {
            let start = 0.05 + self.next_random() * (PULSES_START_WITHIN_SECONDS - 0.05);
            pulses.push((start, 0.4 + 0.6 * self.next_random()));
        }
        Strike {
            age_seconds: 0.0,
            brightness: 1.0 - (1.0 - FARTHEST_BRIGHTNESS) * distance,
            pulses,
        }
    }
}

fn scene_entity(world: &mut World, identifier: Option<SceneEntityIdentifier>) -> Option<Entity> {
    identifier.and_then(|identifier| find_entity_by_identifier(world, identifier))
}

/// Strikes when its time has come in weather of `severity`, and flashes the strike under way.
pub fn follow_lightning(
    world: &mut World,
    lightning: &mut Lightning,
    settings: &LightningSettings,
    severity: f32,
    frame_seconds: f32,
) {
    if severity >= settings.strike_from_severity && settings.flash_light.is_some() {
        let growth = (severity - settings.strike_from_severity)
            / (1.0 - settings.strike_from_severity).max(0.01);
        let seconds_left = match lightning.seconds_to_next_strike {
            Some(seconds_left) => seconds_left - frame_seconds,
            None => lightning.seconds_to_strike_after(settings, growth),
        };
        lightning.seconds_to_next_strike = Some(seconds_left);
        if seconds_left <= 0.0 {
            strike(world, lightning, settings);
            lightning.seconds_to_next_strike = None;
        }
    }
    if std::mem::take(&mut lightning.strike_requested) {
        strike(world, lightning, settings);
    }
    flash(world, lightning, settings, frame_seconds);
}

/// The flash begins, and the thunder is on its way.
fn strike(world: &mut World, lightning: &mut Lightning, settings: &LightningSettings) {
    let distance = lightning.next_random();
    lightning.strike = Some(lightning.new_strike(distance));
    let play = SoundPlay {
        place: SoundPlace::Everywhere,
        parameters: Vec::new(),
        named: vec![(
            DISTANCE_SOUND_PARAMETER.to_owned(),
            SoundValue::Share { share: distance },
        )],
        delay: distance * settings.farthest_distance / SPEED_OF_SOUND,
    };
    let mut audio = world.query::<&WeatherAudio>();
    let thunder = audio.iter(world).next().map(|audio| audio.thunder.clone());
    if let Some(thunder) = thunder {
        play_sound(world, &thunder, play);
    }
}

/// Gives the light and camera the strike's brightness now; between strikes the light is dark.
fn flash(
    world: &mut World,
    lightning: &mut Lightning,
    settings: &LightningSettings,
    frame_seconds: f32,
) {
    let brightness = lightning
        .strike
        .as_ref()
        .map_or(0.0, Strike::brightness_now);
    if let Some(strike) = &mut lightning.strike {
        strike.age_seconds += frame_seconds;
    }
    if lightning
        .strike
        .as_ref()
        .is_some_and(|strike| strike.age_seconds > STRIKE_SECONDS)
    {
        lightning.strike = None;
    }
    let light = scene_entity(world, settings.flash_light);
    if let Some(mut light) = light.and_then(|light| world.get_mut::<SpotLight>(light)) {
        light.luminous_power_lumens = settings.flash_power * brightness;
    }
    let camera = scene_entity(world, settings.flash_camera);
    if let Some(mut camera) = camera.and_then(|camera| world.get_mut::<Camera>(camera)) {
        let authored = *lightning
            .authored_camera_exposure
            .get_or_insert(camera.exposure_compensation);
        camera.exposure_compensation = authored + settings.flash_exposure * brightness;
    }
}
