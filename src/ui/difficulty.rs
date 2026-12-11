use bevy::prelude::*;

use crate::difficulty::{Difficulty, GameConfig};
use crate::game::reset_game_world;
use crate::pipes::Pipe;
use crate::player::{Player, Velocity};
use crate::{GameState, Score, dark_color, hover_color};

#[derive(Component)]
pub struct DifficultyUI;

#[derive(Component, Clone, Copy)]
pub struct DifficultyButton(pub Difficulty);

#[derive(Component)]
pub struct BackButton;

pub fn setup_difficulty_ui(mut commands: Commands) {
    commands.spawn((
        DifficultyUI,
        Node {
            width: percent(100.),
            height: percent(100.),
            position_type: PositionType::Absolute,
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            row_gap: px(14.),
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.55)),
        children![
            (
                Text::new("SELECT DIFFICULTY"),
                TextFont {
                    font_size: 36.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ),
            difficulty_button(Difficulty::Easy, "Easy"),
            difficulty_button(Difficulty::Medium, "Medium"),
            difficulty_button(Difficulty::Hard, "Hard"),
            difficulty_button(Difficulty::Impossible, "Impossible"),
            back_button(),
        ],
    ));
}

fn difficulty_button(d: Difficulty, label: &str) -> impl Bundle {
    (
        Button,
        DifficultyButton(d),
        Node {
            padding: UiRect::axes(px(28.), px(10.)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            min_width: px(240.),
            ..default()
        },
        BackgroundColor(dark_color()),
        children![(
            Text::new(label),
            TextFont {
                font_size: 22.0,
                ..default()
            },
            TextColor(Color::WHITE),
        )],
    )
}

fn back_button() -> impl Bundle {
    (
        Button,
        BackButton,
        Node {
            margin: UiRect::top(px(10.)),
            padding: UiRect::axes(px(28.), px(8.)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            min_width: px(140.),
            ..default()
        },
        BackgroundColor(dark_color()),
        children![(
            Text::new("Back"),
            TextFont {
                font_size: 18.0,
                ..default()
            },
            TextColor(Color::WHITE),
        )],
    )
}

pub fn handle_difficulty_buttons(
    mut commands: Commands,
    mut interaction_query: Query<
        (
            &Interaction,
            &mut BackgroundColor,
            Option<&DifficultyButton>,
            Option<&BackButton>,
        ),
        (Changed<Interaction>, With<Button>),
    >,
    pipes_query: Query<Entity, With<Pipe>>,
    mut player: Single<(&mut Transform, &mut Velocity), With<Player>>,
    mut score: ResMut<Score>,
    mut config: ResMut<GameConfig>,
    mut next_state: ResMut<NextState<GameState>>,
    buttons: Res<ButtonInput<KeyCode>>,
) {
    for (interaction, mut bg_color, diff_btn, back_btn) in &mut interaction_query {
        match *interaction {
            Interaction::Pressed => {
                if let Some(btn) = diff_btn {
                    config.apply_preset(btn.0);
                    reset_game_world(&mut commands, &pipes_query, &mut player, &mut score);
                    next_state.set(GameState::Playing);
                } else if back_btn.is_some() {
                    next_state.set(GameState::Menu);
                }
            }
            Interaction::Hovered => *bg_color = BackgroundColor(hover_color()),
            Interaction::None => *bg_color = BackgroundColor(dark_color()),
        }
    }
    if buttons.any_just_pressed([KeyCode::Escape]) {
        next_state.set(GameState::Menu);
    }
}
