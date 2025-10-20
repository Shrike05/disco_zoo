use crate::probability_map::grid::Grid;
use bevy::prelude::*;

pub struct AnimalPlugin;

impl Plugin for AnimalPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(AllAnimals(vec![
            (AnimalType::Sheep, Grid::fill(true, 4, 1)),
            (AnimalType::Rabbit, Grid::fill(true, 1, 4)),
            (AnimalType::Pig, Grid::fill(true, 2, 2)),
            (AnimalType::Cow, Grid::fill(true, 3, 1)),
            (AnimalType::Horse, Grid::fill(true, 3, 1)),
            (AnimalType::Unicorn, Grid::<bool>::new(vec![true,false,false,false,true,true], 3, 2)),
        ]));
        app.insert_resource(ActiveAnimals(vec![]));
    }
}

type Pattern = Grid<bool>;

#[derive(Resource, Debug, Clone)]
pub struct AllAnimals(pub Vec<(AnimalType, Pattern)>);

#[derive(Resource, Debug, Clone)]
pub struct ActiveAnimals(pub Vec<(AnimalType, Animal)>);

#[derive(Debug, Clone, Copy)]
pub enum AnimalType {
    Sheep,
    Rabbit,
    Pig,
    Cow,
    Horse,
    Unicorn,
}

impl std::fmt::Display for AnimalType{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let result = format!("{:?}", self);
        write!(f, "{}", result)
    }
}

#[derive(Debug, Clone)]
pub struct Animal {
    pub pattern: Pattern,
    pub prior: Grid<f32>,
}
