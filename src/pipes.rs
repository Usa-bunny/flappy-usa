use std::time::Duration;

use bevy::image::{ImageFilterMode, ImageLoaderSettings};
use bevy::prelude::*;

use crate::{CANVAS_SIZE, GameState, PIPE_SPEED};

const PIPE_SIZE: Vec2 = Vec2::new(32., CANVAS_SIZE.y);
const GAP_SIZE: f32 = 100.0;
const DURATION_SPAWN: u64 = 2000;

#[derive(Resource)]
struct PipeSpawnTimer(Timer);

#[derive(Component)]
pub struct Pipe;
#[derive(Component)]
pub struct PipeTop;
#[derive(Component)]
pub struct PipeBottom;
#[derive(Component)]
pub struct PointsGate;

pub struct PipePlugin;

impl Plugin for PipePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(PipeSpawnTimer(Timer::new(
            Duration::from_millis(DURATION_SPAWN),
            TimerMode::Repeating,
        )))
        .add_systems(OnEnter(GameState::Playing), reset_pipe_timer)
        .add_systems(
            FixedUpdate,
            (despawn_pipes, shift_pipes_to_the_left, spawn_pipes)
                .chain()
                .run_if(in_state(GameState::Playing)),
        );
    }
}

fn reset_pipe_timer(mut timer: ResMut<PipeSpawnTimer>) {
    timer.0.reset();
    let almost_done = timer.0.duration().saturating_sub(Duration::from_millis(1));
    timer.0.set_elapsed(almost_done);
}

fn spawn_pipes(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    time: Res<Time>,
    mut timer: ResMut<PipeSpawnTimer>,
) {
    if !timer.0.tick(time.delta()).just_finished() {
        return;
    }
    spawn_pipe(&mut commands, &asset_server, time.elapsed_secs());
}

fn spawn_pipe(commands: &mut Commands, asset_server: &AssetServer, elapsed: f32) {
    let image = asset_server.load_with_settings("pipe.png", |s: &mut ImageLoaderSettings| {
        s.sampler
            .get_or_init_descriptor()
            .set_filter(ImageFilterMode::Nearest);
    });
    let image_mode = SpriteImageMode::Sliced(TextureSlicer {
        border: BorderRect::axes(8., 19.),
        center_scale_mode: SliceScaleMode::Stretch,
        ..default()
    });
    let transform = Transform::from_xyz(CANVAS_SIZE.x / 2.0 + PIPE_SIZE.x / 2.0, 0., 1.);
    let gap_y = (elapsed * 4.2309875).sin() * CANVAS_SIZE.y / 4.;
    let pipe_offset = PIPE_SIZE.y / 2.0 + GAP_SIZE / 2.0;

    commands.spawn((
        transform,
        Visibility::Visible,
        Pipe,
        children![
            (
                Sprite {
                    image: image.clone(),
                    custom_size: Some(PIPE_SIZE),
                    image_mode: image_mode.clone(),
                    ..default()
                },
                Transform::from_xyz(0.0, pipe_offset + gap_y, 1.0),
                PipeTop
            ),
            (
                Visibility::Hidden,
                Sprite {
                    color: Color::WHITE,
                    custom_size: Some(Vec2::new(10.0, GAP_SIZE)),
                    ..default()
                },
                Transform::from_xyz(0.0, gap_y, 1.0),
                PointsGate
            ),
            (
                Sprite {
                    image,
                    custom_size: Some(PIPE_SIZE),
                    image_mode,
                    ..default()
                },
                Transform::from_xyz(0.0, -pipe_offset + gap_y, 1.0),
                PipeBottom
            ),
        ],
    ));
}

pub fn shift_pipes_to_the_left(mut pipes: Query<&mut Transform, With<Pipe>>, time: Res<Time>) {
    for mut pipe in &mut pipes {
        pipe.translation.x -= PIPE_SPEED * time.delta_secs();
    }
}

fn despawn_pipes(mut commands: Commands, pipes: Query<(Entity, &Transform), With<Pipe>>) {
    for (entity, transform) in pipes.iter() {
        if transform.translation.x < -(CANVAS_SIZE.x / 2.0 + PIPE_SIZE.x) {
            commands.entity(entity).despawn();
        }
    }
}
