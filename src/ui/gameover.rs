use bevy::prelude::*;

use crate::game::reset_game_world;
use crate::pipes::Pipe;
use crate::player::{Player, Velocity};
use crate::{GameState, Score, dark_color, hover_color};

#[derive(Component)]
pub struct GameOverUI;

#[derive(Component)]
pub struct RestartButton;

#[derive(Component)]
pub struct HomeButton;

pub fn setup_gameover_ui(mut commands: Commands, score: Res<Score>) {
    commands.spawn((
        GameOverUI,
        Node {
            width: percent(100.),
            height: percent(100.),
            position_type: PositionType::Absolute,
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            row_gap: px(20.),
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.65)),
        children![
            (
                Text::new("GAME OVER"),
                TextFont {
                    font_size: 48.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ),
            (
                Text::new(format!("Skor Akhir: {}", score.0)),
                TextFont {
                    font_size: 28.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ),
            (
                Node {
                    flex_direction: FlexDirection::Row,
                    column_gap: px(16.),
                    ..default()
                },
                children![
                    (
                        Button,
                        RestartButton,
                        Node {
                            padding: UiRect::axes(px(24.), px(12.)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(dark_color()),
                        children![(
                            Text::new("Restart"),
                            TextFont {
                                font_size: 24.0,
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        )],
                    ),
                    (
                        Button,
                        HomeButton,
                        Node {
                            padding: UiRect::axes(px(24.), px(12.)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BackgroundColor(dark_color()),
                        children![(
                            Text::new("Home"),
                            TextFont {
                                font_size: 24.0,
                                ..default()
                            },
                            TextColor(Color::WHITE),
                        )],
                    )
                ]
            )
        ],
    ));
}

pub fn handle_gameover_buttons(
    mut commands: Commands,
    mut interaction_query: Query<
        (
            &Interaction,
            &mut BackgroundColor,
            Option<&RestartButton>,
            Option<&HomeButton>,
        ),
        (Changed<Interaction>, With<Button>),
    >,
    pipes_query: Query<Entity, With<Pipe>>,
    mut player: Single<(&mut Transform, &mut Velocity), With<Player>>,
    mut score: ResMut<Score>,
    mut next_state: ResMut<NextState<GameState>>,
    buttons: Res<ButtonInput<KeyCode>>,
) {
    for (interaction, mut bg_color, is_restart, is_home) in &mut interaction_query {
        match *interaction {
            Interaction::Pressed => {
                reset_game_world(&mut commands, &pipes_query, &mut player, &mut score);
                if is_restart.is_some() {
                    next_state.set(GameState::Playing);
                } else if is_home.is_some() {
                    next_state.set(GameState::Menu);
                }
            }
            Interaction::Hovered => *bg_color = BackgroundColor(hover_color()),
            Interaction::None => *bg_color = BackgroundColor(dark_color()),
        }
    }
    if buttons.any_just_pressed([KeyCode::Space, KeyCode::Enter]) {
        reset_game_world(&mut commands, &pipes_query, &mut player, &mut score);
        next_state.set(GameState::Playing);
        return;
    }
    if buttons.any_just_pressed([KeyCode::Escape]) {
        next_state.set(GameState::Menu);
    }
}
