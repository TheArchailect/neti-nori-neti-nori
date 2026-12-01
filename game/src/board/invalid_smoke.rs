//! The smoke off the board's edges, the fog of the Board's influence map, turns from its authored
//! colour toward the rules' `invalid_smoke_colour` as far as the board shows it is invalid. The
//! saved colour stays the authored one.

use altar_game_kit::{
    ComponentDrive, DriveOutcome, DrivenPath, INFLUENCE_MAP_COMPONENT_KEY, InfluenceMap,
    LinearColor, authored_structured,
};
use bevy_ecs::prelude::{Entity, World};

use crate::play::PlayState;
use crate::settings::BoardRules;

/// The Board's rules drive its influence map's fog colour.
pub const INVALID_SMOKE_DRIVE: ComponentDrive = ComponentDrive {
    sets: &[DrivenPath::new(
        INFLUENCE_MAP_COMPONENT_KEY,
        "density.fog_color",
    )],
    reads: &[],
    places: false,
    apply: tint_smoke,
};

/// 0 to 1; zero where no session plays the board.
fn invalid_shown(world: &World, board: Entity) -> f32 {
    let session = world
        .get_resource::<PlayState>()
        .and_then(|play| play.session.as_ref());
    session
        .filter(|session| session.board_entity == board)
        .map_or(0.0, |session| session.invalid_shown)
}

fn authored_fog_colour(world: &World, board: Entity) -> Option<LinearColor> {
    let authored = authored_structured(world, board, INFLUENCE_MAP_COMPONENT_KEY)?;
    serde_json::from_value(authored.get("density")?.get("fog_color")?.clone()).ok()
}

fn tint_smoke(world: &mut World, board: Entity, _: &[Entity]) -> DriveOutcome {
    let shown = invalid_shown(world, board);
    let invalid_colour = world
        .get::<BoardRules>(board)
        .map(|rules| rules.invalid_smoke_colour);
    let (Some(invalid_colour), Some(authored)) =
        (invalid_colour, authored_fog_colour(world, board))
    else {
        return DriveOutcome::default();
    };
    if shown <= 0.0 {
        return DriveOutcome::default();
    }
    let LinearColor(from) = authored;
    let LinearColor(to) = invalid_colour;
    let tinted = LinearColor(std::array::from_fn(|channel| {
        from[channel] + (to[channel] - from[channel]) * shown
    }));
    let Some(mut influence_map) = world.get_mut::<InfluenceMap>(board) else {
        return DriveOutcome::default();
    };
    let moved = influence_map.density.fog_color != tinted;
    influence_map.density.fog_color = tinted;
    DriveOutcome { acted: true, moved }
}
