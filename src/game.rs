use bevy::prelude::*;

use crate::CANVAS_SIZE;
use crate::events::Score;
use crate::pipes::Pipe;
use crate::player::{Player, Velocity};

pub fn reset_game_world(
    commands: &mut Commands,
    pipes_query: &Query<Entity, With<Pipe>>,
    player: &mut Single<(&mut Transform, &mut Velocity), With<Player>>,
    score: &mut ResMut<Score>,
) {
    score.0 = 0;
    player.0.translation = Vec3::new(-CANVAS_SIZE.x / 4.0, 0.0, 1.0);
    player.0.rotation = Quat::IDENTITY;
    player.1.0 = Vec2::ZERO;

    for pipe in pipes_query {
        commands.entity(pipe).despawn();
    }
}
