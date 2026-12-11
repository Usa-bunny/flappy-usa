use bevy::prelude::*;

use crate::{GameState, dark_color, hover_color};

#[derive(Component)]
pub struct HomeUI;

#[derive(Component)]
pub struct PlayButton;

#[derive(Component)]
pub struct ExitButton;

pub fn setup_home_ui(mut commands: Commands) {
    commands.spawn((
        HomeUI,
        Node {
            width: percent(100.),
            height: percent(100.),
            position_type: PositionType::Absolute,
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            row_gap: px(24.),
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.45)),
        children![
            (
                Text::new("FLAPPY USA"),
                TextFont {
                    font_size: 52.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ),
            (
                Button,
                PlayButton,
                Node {
                    padding: UiRect::axes(px(36.), px(14.)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(dark_color()),
                children![(
                    Text::new("Play"),
                    TextFont {
                        font_size: 28.0,
                        ..default()
                    },
                    TextColor(Color::WHITE),
                )],
            ),
            (
                Button,
                ExitButton,
                Node {
                    padding: UiRect::axes(px(36.), px(14.)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(dark_color()),
                children![(
                    Text::new("Exit"),
                    TextFont {
                        font_size: 28.0,
                        ..default()
                    },
                    TextColor(Color::WHITE),
                )],
            )
        ],
    ));
}

pub fn handle_home_buttons(
    mut interaction_query: Query<
        (&Interaction, &mut BackgroundColor),
        (Changed<Interaction>, With<PlayButton>),
    >,
    mut next_state: ResMut<NextState<GameState>>,
    buttons: Res<ButtonInput<KeyCode>>,
) {
    for (interaction, mut bg_color) in &mut interaction_query {
        match *interaction {
            Interaction::Pressed => next_state.set(GameState::DifficultySelect),
            Interaction::Hovered => *bg_color = BackgroundColor(hover_color()),
            Interaction::None => *bg_color = BackgroundColor(dark_color()),
        }
    }
    if buttons.any_just_pressed([KeyCode::Space, KeyCode::Enter]) {
        next_state.set(GameState::DifficultySelect);
        return;
    }
}

pub fn handle_exit_buttons(
    mut interaction_query: Query<
        (&Interaction, &mut BackgroundColor),
        (Changed<Interaction>, With<ExitButton>),
    >,
    mut exit: MessageWriter<AppExit>,
) {
    for (interaction, mut bg_color) in &mut interaction_query {
        match *interaction {
            Interaction::Pressed => {
                exit.write(AppExit::Success);
            }
            Interaction::Hovered => *bg_color = BackgroundColor(hover_color()),
            Interaction::None => *bg_color = BackgroundColor(dark_color()),
        }
    }
}
