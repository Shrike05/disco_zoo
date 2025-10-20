use bevy::prelude::*;

use crate::probability_map::{animals::AnimalPlugin, disco_map::DiscoMapPlugin};
mod probability_map;
mod sidebar;

const SQUARE_SIZE: usize = 5;

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins,
            AnimalPlugin,
            DiscoMapPlugin,
            sidebar::SidebarPlugin,
        ))
        .add_systems(Startup, setup_camera)
        .run();
}

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d::default());
}
