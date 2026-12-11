use bevy::prelude::*;

pub mod background;
pub mod collision;
pub mod difficulty;
pub mod events;
pub mod game;
pub mod pipes;
pub mod player;
pub mod state;
pub mod ui;

pub use background::BackgroundPlugin;
pub use collision::CollisionPlugin;
pub use difficulty::GameConfig;
pub use events::{EndGame, Score, ScorePoint};
pub use pipes::PipePlugin;
pub use player::PlayerPlugin;
pub use state::GameState;
pub use ui::UiPlugin;

pub const CANVAS_SIZE: Vec2 = Vec2::new(480., 270.);
pub const PLAYER_SIZE: f32 = 25.0;

pub fn dark_color() -> Color {
    Srgba::hex("#282828").unwrap().into()
}
pub fn hover_color() -> Color {
    Srgba::hex("#454545").unwrap().into()
}
