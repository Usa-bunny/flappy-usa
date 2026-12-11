use crate::GameState;
use bevy::prelude::*;

mod difficulty;
mod gameover;
mod home;
mod score;

pub use difficulty::DifficultyUI;
pub use gameover::GameOverUI;
pub use home::HomeUI;

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, score::spawn_score_text)
            .add_systems(
                Update,
                score::score_update.run_if(resource_changed::<crate::Score>),
            )
            .add_systems(OnEnter(GameState::Menu), home::setup_home_ui)
            .add_systems(
                Update,
                (home::handle_home_buttons, home::handle_exit_buttons)
                    .run_if(in_state(GameState::Menu)),
            )
            .add_systems(OnExit(GameState::Menu), despawn_ui::<HomeUI>)
            .add_systems(
                OnEnter(GameState::DifficultySelect),
                difficulty::setup_difficulty_ui,
            )
            .add_systems(
                Update,
                difficulty::handle_difficulty_buttons.run_if(in_state(GameState::DifficultySelect)),
            )
            .add_systems(
                OnExit(GameState::DifficultySelect),
                despawn_ui::<DifficultyUI>,
            )
            .add_systems(OnEnter(GameState::GameOver), gameover::setup_gameover_ui)
            .add_systems(
                Update,
                gameover::handle_gameover_buttons.run_if(in_state(GameState::GameOver)),
            )
            .add_systems(OnExit(GameState::GameOver), despawn_ui::<GameOverUI>);
    }
}

pub fn despawn_ui<T: Component>(mut commands: Commands, query: Query<Entity, With<T>>) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}
