use crate::{
    SQUARE_SIZE,
    probability_map::{
        grid::{
            Grid,
            GridValue::{self, Animal, Empty, Unknown},
        },
        tiles::{MouseState, Tile, interact_tiles, setup_tiles},
    },
};
use bevy::prelude::*;

pub struct ProbabilityMapPlugin;

impl Plugin for ProbabilityMapPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(MouseState::NotFound);
        app.add_systems(Startup, setup_tiles);
        app.add_systems(Update, (interact_tiles, update_probability_maps));
    }
}

#[derive(Resource)]
pub struct ProbabilityMaps {
    pub active_map: Option<String>,
    pub maps: Vec<ProbabilityMap>,
}

impl ProbabilityMaps {
    pub fn get_active_map(&mut self) -> Option<&mut ProbabilityMap> {
        if let Some(active_map) = &self.active_map {
            self.maps.iter_mut().find(|x| x.name == *active_map)
        } else {
            None
        }
    }
}

#[derive(Resource)]
pub struct ProbabilityMap {
    pub name: String,
    pub probabilities: Grid<GridValue>,
    pub pattern: Grid<GridValue>,
    pub known_values: Vec<(Tile, GridValue)>,
}

impl Default for ProbabilityMap {
    fn default() -> Self {
        ProbabilityMap {
            name: "default".to_string(),
            probabilities: Grid::fill(Unknown(0.), SQUARE_SIZE, SQUARE_SIZE),
            pattern: Grid::fill(GridValue::Unknown(0.), 1, 4),
            known_values: vec![],
        }
    }
}

impl ProbabilityMap {
    pub fn new(name: impl Into<String>, pattern: Grid<GridValue>) -> ProbabilityMap {
        ProbabilityMap {
            name: name.into(),
            probabilities: Grid::fill(Unknown(0.), SQUARE_SIZE, SQUARE_SIZE),
            pattern: pattern,
            known_values: vec![],
        }
    }
}

fn update_probability_maps(mut maps: ResMut<ProbabilityMaps>) {
    for mut map in maps.maps.iter_mut() {
        update_probability_map(&mut map);
    }
}

fn update_probability_map(map: &mut ProbabilityMap) {
    let base_probability: f32 = 1. / (SQUARE_SIZE * SQUARE_SIZE) as f32;
    map.probabilities.values.iter_mut().for_each(|x| {
        *x = match x {
            Animal => Animal,
            Empty => Empty,
            Unknown(_) => Unknown(0.),
        }
    });

    for i in 0..map.probabilities.values.len() {
        let (x, y) = map.probabilities.get_coordinates_at_index(i);

        //Only check where the pattern fits
        if x > map.probabilities.width - map.pattern.width
            || y > map.probabilities.height - map.pattern.height
        {
            continue;
        }

        //check that all known values of 1 are covered
        let valid = map
            .known_values
            .iter()
            .fold(true, |acc: bool, (tile, known_val)| {
                // check that this known value is found in the pattern
                let found_val =
                    map.pattern
                        .values
                        .iter()
                        .enumerate()
                        .fold(false, |acc: bool, (j, val)| {
                            let (p_x, p_y) = map.pattern.get_coordinates_at_index(j);
                            if x + p_x == tile.x as usize && y + p_y == tile.y as usize {
                                acc || known_val == val
                            } else {
                                acc
                            }
                        });

                acc && found_val
            });

        if !valid {
            continue;
        }

        for j in 0..map.pattern.values.len() {
            let (p_x, p_y) = map.pattern.get_coordinates_at_index(j);

            let map_value = match map.probabilities.get(x + p_x, y + p_y) {
                Unknown(val) => val,
                Empty => continue,
                Animal => continue,
            };

            let value = match map.pattern.values[j] {
                Unknown(val) => val,
                Empty => 0.,
                Animal => 1.,
            };

            map.probabilities.set(
                x + p_x,
                y + p_y,
                Unknown(map_value + base_probability * value),
            );
        }
    }
}
