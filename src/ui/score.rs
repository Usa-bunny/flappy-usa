use crate::{Score, dark_color};
use bevy::prelude::*;

#[derive(Component)]
pub struct ScoreText;

pub fn spawn_score_text(mut commands: Commands) {
    commands.spawn((
        Node {
            width: percent(100.),
            margin: px(20.).top(),
            ..default()
        },
        Text::new("0"),
        TextLayout::new_with_justify(Justify::Center),
        TextFont {
            font_size: 33.0,
            ..default()
        },
        TextColor(dark_color()),
        ScoreText,
    ));
}

pub fn score_update(mut q: Query<&mut Text, With<ScoreText>>, score: Res<Score>) {
    for mut text in &mut q {
        text.0 = score.0.to_string();
    }
}
