//! The weather: the scene's Weather Settings take the environment from calm to severe as the boards
//! grow, and lightning strikes once it is severe enough. The inspector's buttons show either end
//! while a game runs, and the environment follows the values as they are typed.

mod lightning;

use altar_game_kit::{
    ComponentHeaderAction, ComponentInspection, FrameClock, blend_environment, environment_between,
};
use bevy_ecs::prelude::{Entity, Resource, World};

use crate::settings::WeatherSettings;
use lightning::{Lightning, follow_lightning};

/// How long the weather takes to follow a severity shown or values typed.
const SHOWN_SEVERITY_BLEND_SECONDS: f32 = 0.3;

/// 0 to 1, for a board of `board_size`.
fn severity_of_board(settings: &WeatherSettings, board_size: usize) -> f32 {
    let (calm, severe) = (
        settings.calm_board_size as f32,
        settings.severe_board_size as f32,
    );
    ((board_size as f32 - calm) / (severe - calm).max(1.0)).clamp(0.0, 1.0)
}

#[derive(Resource, Default)]
pub struct Weather {
    /// Shown in place of the board's own severity.
    shown_severity: Option<f32>,
    /// The environment blended toward: its severity, and the settings it came from.
    environment_target: Option<(f32, WeatherSettings)>,
    lightning: Lightning,
}

/// How long the environment takes to reach `target`; none where it is there already.
fn environment_blend_seconds(
    previous_target: Option<&(f32, WeatherSettings)>,
    target: &(f32, WeatherSettings),
    severity_shown: bool,
) -> Option<f32> {
    let Some((previous_severity, previous_settings)) = previous_target else {
        return Some(0.0);
    };
    let edited =
        previous_settings.calm != target.1.calm || previous_settings.severe != target.1.severe;
    match *previous_severity != target.0 {
        true if severity_shown => Some(SHOWN_SEVERITY_BLEND_SECONDS),
        true => Some(target.1.environment_blend),
        false if edited => Some(SHOWN_SEVERITY_BLEND_SECONDS),
        false => None,
    }
}

/// Blends the environment to the board's weather, or to the severity shown, and follows lightning.
pub fn follow_weather(world: &mut World, board_size: usize) {
    let mut found = world.query::<&WeatherSettings>();
    let Some(settings) = found.iter(world).next().cloned() else {
        return;
    };
    let mut weather = world.remove_resource::<Weather>().unwrap_or_default();
    let severity = weather
        .shown_severity
        .unwrap_or_else(|| severity_of_board(&settings, board_size));
    let target = (severity, settings);
    let shown = weather.shown_severity.is_some();
    if let Some(seconds) =
        environment_blend_seconds(weather.environment_target.as_ref(), &target, shown)
    {
        let environment = environment_between(world, (&target.1.calm, &target.1.severe), target.0);
        blend_environment(world, &environment, seconds);
    }
    let frame_seconds = world
        .get_resource::<FrameClock>()
        .map_or(0.0, |clock| clock.delta_seconds);
    follow_lightning(
        world,
        &mut weather.lightning,
        &target.1.lightning,
        target.0,
        frame_seconds,
    );
    weather.environment_target = Some(target);
    world.insert_resource(weather);
}

/// False without weather under way.
pub fn strike_lightning_now(world: &mut World) -> bool {
    let mut weather = world.get_resource_mut::<Weather>();
    if let Some(weather) = &mut weather {
        weather.lightning.strike_next_frame();
    }
    weather.is_some()
}

/// Shows the weather of a severity, or the board's own again with none; false without weather
/// under way.
pub fn show_weather_severity(world: &mut World, severity: Option<f32>) -> bool {
    let mut weather = world.get_resource_mut::<Weather>();
    if let Some(weather) = &mut weather {
        weather.shown_severity = severity.map(|severity| severity.clamp(0.0, 1.0));
    }
    weather.is_some()
}

pub fn end_weather(world: &mut World) {
    world.remove_resource::<Weather>();
}

/// The inspector block's header: the severity shown, and buttons to show either end or the board's.
pub fn inspect_weather(world: &World, _entity: Entity) -> ComponentInspection {
    let shown_severity = world
        .get_resource::<Weather>()
        .and_then(|weather| weather.shown_severity);
    let status = match shown_severity {
        Some(severity) if severity <= 0.0 => "showing calm",
        Some(severity) if severity >= 1.0 => "showing severe",
        Some(_) => "showing halfway",
        None => "by the board",
    };
    let action = |label: &str, line: &str| ComponentHeaderAction {
        label: label.to_owned(),
        line: line.to_owned(),
    };
    ComponentInspection {
        header_status: status.to_owned(),
        header_actions: vec![
            action("Calm", "neti_nori.show_weather severity: 0"),
            action("Halfway", "neti_nori.show_weather severity: 0.5"),
            action("Severe", "neti_nori.show_weather severity: 1"),
            action("By board", "neti_nori.show_weather"),
        ],
        ..ComponentInspection::default()
    }
}
