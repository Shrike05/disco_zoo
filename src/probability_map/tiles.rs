use bevy::prelude::*;

use crate::probability_map::{grid::GridValue, probability_map::ProbabilityMaps};

#[derive(Resource)]
pub enum MouseState {
    Found,
    NotFound,
}

#[derive(Component, Clone, Copy)]
pub struct Tile {
    pub x: i32,
    pub y: i32,
}

pub fn setup_tiles(mut commands: Commands) {
    let mut parent = commands.spawn(Node {
        display: Display::Flex,
        height: Val::Percent(100.),
        aspect_ratio: Some(1.),
        justify_self: JustifySelf::Center,
        flex_direction: FlexDirection::Column,
        justify_content: JustifyContent::SpaceBetween,
        align_items: AlignItems::Stretch,
        ..default()
    });

    parent.with_children(|parent| {
        let size = 5;

        for y in 0..size {
            let mut row = parent.spawn(Node {
                display: Display::Flex,
                flex_grow: 1.,
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Stretch,
                ..default()
            });

            row.with_children(|row| {
                for x in 0..size {
                    row.spawn((
                        Node {
                            flex_grow: 1.,
                            margin: UiRect::all(Val::Px(5.)),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(1., 0., 0.)),
                        BorderColor::all(Color::BLACK),
                        Interaction::None,
                        Tile { x: x, y: y },
                    ));
                }
            });
        }
    });
}

pub fn interact_tiles(
    mut tiles_query: Query<(&Interaction, &mut BackgroundColor, &Tile)>,
    mut maps: ResMut<ProbabilityMaps>,
    mouse_button: Res<ButtonInput<MouseButton>>,
    mouse_state: Res<MouseState>,
) {
    for (interaction, mut background_color, tile) in tiles_query.iter_mut() {
        let map = match maps.get_active_map() {
            Some(map) => map,
            None => &mut maps.maps[0],
        };

        let base_color: Color = match map.probabilities.get(tile.x as usize, tile.y as usize) {
            super::grid::GridValue::Unknown(val) => Color::srgb(1. - 5. * val, 0., 0.),
            super::grid::GridValue::Empty => Color::BLACK,
            super::grid::GridValue::Animal => Color::srgb(0., 1., 0.),
        };

        match interaction {
            Interaction::Pressed => {
                if mouse_button.just_pressed(MouseButton::Left) {
                    match *mouse_state {
                        MouseState::Found => {
                            map.known_values.push((tile.clone(), GridValue::Animal));
                            map.probabilities.set(
                                tile.x as usize,
                                tile.y as usize,
                                GridValue::Animal,
                            );
                        }
                        MouseState::NotFound => {
                            map.known_values.push((tile.clone(), GridValue::Empty));
                            map.probabilities.set(
                                tile.x as usize,
                                tile.y as usize,
                                GridValue::Empty,
                            );
                        }
                    }
                }
            }
            _ => background_color.0 = base_color,
        }
    }
}
