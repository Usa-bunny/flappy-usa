use bevy::color::palettes::tailwind::RED_400;
use bevy::math::bounding::{Aabb2d, BoundingCircle, IntersectsVolume};
use bevy::prelude::*;

use crate::events::{EndGame, ScorePoint};
use crate::pipes::{PipeBottom, PipeTop, PointsGate};
use crate::player::Player;
use crate::{GameState, PLAYER_SIZE};

pub struct CollisionPlugin;

impl Plugin for CollisionPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            FixedUpdate,
            check_collisions.run_if(in_state(GameState::Playing)),
        );
    }
}

fn check_collisions(
    mut commands: Commands,
    player: Single<(&Sprite, Entity), With<Player>>,
    pipe_segments: Query<(&Sprite, Entity), Or<(With<PipeTop>, With<PipeBottom>)>>,
    pipe_gaps: Query<(&Sprite, Entity), With<PointsGate>>,
    mut gizmos: Gizmos,
    transform_helper: TransformHelper,
) -> Result<()> {
    let player_transform = transform_helper.compute_global_transform(player.1)?;
    let player_collider =
        BoundingCircle::new(player_transform.translation().xy(), PLAYER_SIZE / 2.);
    gizmos.circle_2d(
        player_transform.translation().xy(),
        PLAYER_SIZE / 2.,
        RED_400,
    );

    for (sprite, entity) in &pipe_segments {
        let t = transform_helper.compute_global_transform(entity)?;
        let size = sprite.custom_size.unwrap();
        let collider = Aabb2d::new(t.translation().xy(), size / 2.);
        gizmos.rect_2d(t.translation().xy(), size, RED_400);

        if player_collider.intersects(&collider) {
            commands.trigger(EndGame);
        }
    }

    for (sprite, entity) in &pipe_gaps {
        let t = transform_helper.compute_global_transform(entity)?;
        let size = sprite.custom_size.unwrap();
        let collider = Aabb2d::new(t.translation().xy(), size / 2.);
        gizmos.rect_2d(t.translation().xy(), size, RED_400);

        if player_collider.intersects(&collider) {
            commands.trigger(ScorePoint);
            commands.entity(entity).despawn();
        }
    }

    Ok(())
}
