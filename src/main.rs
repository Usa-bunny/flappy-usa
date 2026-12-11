use bevy::camera::ScalingMode;
use bevy::prelude::*;
use bevy_embedded_assets::{EmbeddedAssetPlugin, PluginMode};
use flappy_usa::*;

fn main() -> AppExit {
    App::new()
        .add_plugins(EmbeddedAssetPlugin {
            mode: PluginMode::ReplaceDefault,
        })
        .add_plugins((
            DefaultPlugins,
            PlayerPlugin,
            PipePlugin,
            BackgroundPlugin,
            CollisionPlugin,
            UiPlugin,
        ))
        .init_resource::<Score>()
        .init_resource::<GameConfig>()
        .init_state::<GameState>()
        .add_systems(Startup, setup_camera)
        .add_observer(
            |_: On<EndGame>, mut next_state: ResMut<NextState<GameState>>| {
                next_state.set(GameState::GameOver);
            },
        )
        .add_observer(|_: On<ScorePoint>, mut score: ResMut<Score>| {
            score.0 += 1;
        })
        .run()
}

fn setup_camera(mut commands: Commands, mut config_store: ResMut<GizmoConfigStore>) {
    let (config, _) = config_store.config_mut::<DefaultGizmoConfigGroup>();
    config.enabled = false;

    commands.spawn((
        Camera2d,
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::AutoMax {
                max_width: CANVAS_SIZE.x,
                max_height: CANVAS_SIZE.y,
            },
            ..OrthographicProjection::default_2d()
        }),
    ));
}
