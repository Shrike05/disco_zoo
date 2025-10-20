use bevy::prelude::*;

use crate::probability_map::{
    animals::AnimalType,
    grid::{Grid},
    tiles::{Tile, setup_tiles},
};

pub struct DiscoMapPlugin;

impl Plugin for DiscoMapPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(DiscoMap {
            map: Grid::fill(DiscoTile::Unknown, 5, 5),
        });
        app.add_observer(tile_clicked);
        app.add_systems(Startup, setup_tiles);
        app.add_systems(Update, (update_disco_map, tiles_interacted));
    }
}

#[derive(Debug, Clone, Copy)]
pub enum DiscoTile {
    Animal(AnimalType),
    Unknown,
    None,
}

#[derive(Resource, Debug)]
pub struct DiscoMap {
    pub map: Grid<DiscoTile>,
}

#[derive(Event)]
pub struct TileClicked {
    position: Tile,
    animal_type: Option<AnimalType>,
}

fn tile_clicked(click_event: On<TileClicked>, mut disco_map: ResMut<DiscoMap>) {
    let position = click_event.event().position;
    if let Some(animal_type) = click_event.event().animal_type {
        disco_map.map.set(
            position.x as usize,
            position.y as usize,
            DiscoTile::Animal(animal_type),
        );
    } else {
        disco_map
            .map
            .set(position.x as usize, position.y as usize, DiscoTile::None);
    }
}

fn update_disco_map(
    mut tiles_query: Query<(&mut BackgroundColor, &Tile)>,
    disco_map: Res<DiscoMap>,
) {
    if !disco_map.is_changed() {
        return;
    }

    for (mut bg, tile) in tiles_query.iter_mut() {
        let val = disco_map.map.get(tile.x as usize, tile.y as usize);

        let target_color = match val {
            DiscoTile::Animal(_animal_type) => Color::srgb(0., 1., 0.),
            DiscoTile::None => Color::BLACK,
            DiscoTile::Unknown => Color::srgb(0.5, 0., 0.),
        };

        bg.0 = target_color;
    }
}

fn tiles_interacted(
    tiles_query: Query<(&Interaction, &Tile), Changed<Interaction>>,
    mut commands: Commands
){
    for (interaction, tile) in tiles_query{
        match interaction{
            Interaction::Pressed => commands.trigger(TileClicked{
                position: *tile,
                animal_type: None
            }),
            Interaction::Hovered => (),
            Interaction::None => (),
        }
    }
}