use bevy::prelude::*;

use crate::probability_map::{
    animals::{AllAnimals, AnimalType}, tiles::MouseState
};

pub struct SidebarPlugin;

impl Plugin for SidebarPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_ui);
        app.add_systems(Update, (
            update_animal_boxes, 
        //    update_toggle_mouse
        ));
    }
}

#[derive(Component)]
struct ToggleMouse;

#[derive(Component)]
struct AnimalBox {
    animal_type: AnimalType,
}

fn setup_ui(mut commands: Commands, animals: Res<AllAnimals>) {
    let animal_names: Vec<AnimalType> = animals.0
        .iter()
        .map(|map | map.0)
        .collect();

    // Parent container on the left side of the screen
    let mut parent = commands.spawn(Node {
        display: Display::Flex,
        flex_direction: FlexDirection::Column,
        justify_content: JustifyContent::FlexStart,
        align_items: AlignItems::FlexStart,
        width: Val::Px(200.),
        height: Val::Percent(100.),
        margin: UiRect::all(Val::Px(10.)),
        ..default()
    });

    toggle_mouse(&mut parent);
    animal_boxes(&mut parent, animal_names);
}

fn animal_boxes(parent: &mut EntityCommands, animals: Vec<AnimalType>) {
    parent.with_children(|parent| {
        for animal_type in animals.iter() {
            parent
                .spawn((
                    Node {
                        display: Display::Flex,
                        flex_direction: FlexDirection::Row,
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        width: Val::Percent(100.),
                        height: Val::Px(40.),
                        margin: UiRect::vertical(Val::Px(5.)),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.8, 0.8, 0.8)),
                    BorderColor::all(Color::BLACK),
                    Interaction::None,
                    AnimalBox {
                        animal_type: *animal_type,
                    },
                ))
                .with_children(|box_node| {
                    box_node.spawn((Text::new(animal_type.to_string()), TextColor(Color::BLACK)));
                });
        }
    });
}

fn toggle_mouse(parent: &mut EntityCommands) {
    parent.with_children(|parent| {
        parent.spawn((
            Node {
                display: Display::Flex,
                flex_direction: FlexDirection::Row,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                width: Val::Percent(100.),
                height: Val::Px(40.),
                margin: UiRect::vertical(Val::Px(5.)),
                ..default()
            },
            BackgroundColor(Color::srgb(0.8, 0.8, 0.8)),
            BorderColor::all(Color::BLACK),
            Interaction::None,
            ToggleMouse,
        ));
    });
}

fn update_animal_boxes(
    mut query: Query<(&Interaction, &mut BackgroundColor, &AnimalBox), Changed<Interaction>>,
) {
    for (interaction, mut color, animal) in &mut query {
        match *interaction {
            Interaction::Hovered => {
                *color = BackgroundColor(Color::srgb(0.6, 0.6, 0.6)); // darker on hover
            }
            Interaction::None => {
                *color = BackgroundColor(Color::srgb(0.8, 0.8, 0.8)); // normal color
            }
            Interaction::Pressed => {
                *color = BackgroundColor(Color::srgb(0.4, 0.4, 0.4)); // even darker on press
            }
        }
    }
}

fn update_toggle_mouse(
    mut query: Query<
        (&Interaction, &mut BackgroundColor),
        (Changed<Interaction>, With<ToggleMouse>),
    >,
    mut state: ResMut<MouseState>,
) {
    let button_query = query
        .iter_mut()
        .next();

    if button_query.is_none(){
        return;
    }

    let (interaction, mut color) = button_query.unwrap();

    match interaction {
        Interaction::Hovered => {
            *color = BackgroundColor(Color::srgb(0.6, 0.6, 0.6)); // darker on hover
        }
        Interaction::None => {
            match *state{
                MouseState::Found => *color = BackgroundColor(Color::srgb(0., 0.8, 0.)),
                MouseState::NotFound => *color = BackgroundColor(Color::srgb(0.8, 0., 0.))
            }
        }
        Interaction::Pressed => {
            *color = BackgroundColor(Color::srgb(0.4, 0.4, 0.4)); // even darker on press
            match *state{
                MouseState::Found => *state = MouseState::NotFound,
                MouseState::NotFound => *state = MouseState::Found,
            }
        }
    }
}
