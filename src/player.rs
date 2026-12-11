use crate::difficulty::GameConfig;
use crate::{CANVAS_SIZE, EndGame, GameState, PLAYER_SIZE};
use bevy::prelude::*;

#[derive(Component)]
#[require(Velocity)]
pub struct Player;

#[derive(Component, Default)]
pub struct Velocity(pub Vec2);

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_player)
            .add_systems(
                FixedUpdate,
                (gravity, check_in_bounds)
                    .chain()
                    .run_if(in_state(GameState::Playing)),
            )
            .add_systems(
                Update,
                (controls, enforce_bird_direction).run_if(in_state(GameState::Playing)),
            );
    }
}

fn spawn_player(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn((
        Player,
        Sprite {
            custom_size: Some(Vec2::splat(PLAYER_SIZE)),
            image: asset_server.load("usa1.png"),
            color: Color::BLACK,
            ..default()
        },
        Transform::from_xyz(-CANVAS_SIZE.x / 4.0, 0.0, 1.0),
    ));
}

fn gravity(
    mut q: Query<(&mut Transform, &mut Velocity)>,
    time: Res<Time>,
    config: Res<GameConfig>,
) {
    for (mut transform, mut velocity) in &mut q {
        velocity.0.y -= config.gravity * time.delta_secs();
        transform.translation.x += velocity.0.x * time.delta_secs();
        transform.translation.y += velocity.0.y * time.delta_secs();
    }
}

fn controls(
    mut velocity: Single<&mut Velocity, With<Player>>,
    buttons: Res<ButtonInput<KeyCode>>,
    config: Res<GameConfig>,
) {
    let v = config.force_velocity;
    if buttons.any_just_pressed([KeyCode::KeyW]) {
        velocity.0.y = v;
    }
    if buttons.any_just_pressed([KeyCode::KeyS]) {
        velocity.0.y = -v;
    }
    if buttons.any_just_pressed([KeyCode::KeyD]) {
        velocity.0.x = v;
    }
    if buttons.any_just_pressed([KeyCode::KeyA]) {
        velocity.0.x = -v;
    }
}

fn check_in_bounds(player: Single<&Transform, With<Player>>, mut commands: Commands) {
    let y = player.translation.y;
    if y < -CANVAS_SIZE.y / 2.0 - PLAYER_SIZE || y > CANVAS_SIZE.y / 2.0 + PLAYER_SIZE {
        commands.trigger(EndGame);
    }
}

fn enforce_bird_direction(
    mut player: Single<(&mut Transform, &Velocity), With<Player>>,
    config: Res<GameConfig>,
) {
    let v = Vec2::new(config.pipe_speed, player.1.0.y);
    player.0.rotation = Quat::from_rotation_z(v.to_angle());
}
