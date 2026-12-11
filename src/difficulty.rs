use bevy::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Resource)]
pub enum Difficulty {
    Easy,
    #[default]
    Medium,
    Hard,
    Impossible,
}

#[derive(Resource, Debug, Clone)]
pub struct GameConfig {
    pub difficulty: Difficulty,
    pub pipe_speed: f32,
    pub gap_size: f32,
    pub spawn_duration_ms: u64,
    pub force_velocity: f32,
    pub gravity: f32,
}

impl Default for GameConfig {
    fn default() -> Self {
        Self::preset(Difficulty::Medium)
    }
}

impl GameConfig {
    pub fn preset(difficulty: Difficulty) -> Self {
        match difficulty {
            Difficulty::Easy => Self {
                difficulty,
                pipe_speed: 80.0,
                gap_size: 140.0,
                spawn_duration_ms: 2500,
                force_velocity: 350.0,
                gravity: 900.0,
            },
            Difficulty::Medium => Self {
                difficulty,
                pipe_speed: 100.0,
                gap_size: 100.0,
                spawn_duration_ms: 2000,
                force_velocity: 400.0,
                gravity: 1000.0,
            },
            Difficulty::Hard => Self {
                difficulty,
                pipe_speed: 150.0,
                gap_size: 80.0,
                spawn_duration_ms: 1500,
                force_velocity: 450.0,
                gravity: 1100.0,
            },
            Difficulty::Impossible => Self {
                difficulty,
                pipe_speed: 200.0,
                gap_size: 60.0,
                spawn_duration_ms: 1000,
                force_velocity: 500.0,
                gravity: 1200.0,
            },
        }
    }

    pub fn apply_preset(&mut self, difficulty: Difficulty) {
        *self = Self::preset(difficulty);
    }
}
