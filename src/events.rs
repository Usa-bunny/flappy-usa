use bevy::prelude::*;

#[derive(Event)]
pub struct EndGame;

#[derive(Event)]
pub struct ScorePoint;

#[derive(Resource, Default)]
pub struct Score(pub u32);
