use std::ops::Div;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GridValue {
    Unknown(f32),
    Empty,
    Animal,
}

#[derive(Debug, Clone)]
pub struct Grid<T: Clone + Copy> {
    pub values: Vec<T>,
    pub width: usize,
    pub height: usize,
}


impl<T: Clone + Copy> Grid<T> {
    pub fn new(values: Vec<T>, width: usize, height: usize) -> Grid<T> {
        if values.len() != width * height {
            panic!("failed in creating Grid object, values entered have incorrect shape");
        }

        Grid {
            values: values,
            width: width,
            height: height,
        }
    }

    pub fn fill(value: T, width: usize, height: usize) -> Grid<T> {
        Grid {
            values: vec![value; (width * height) as usize],
            width: width,
            height: height,
        }
    }

    pub fn get(&self, x: usize, y: usize) -> T {
        self.values[y * self.width + x]
    }

    pub fn set(&mut self, x: usize, y: usize, new_value: T) {
        self.values[y * self.width + x] = new_value;
    }

    pub fn get_coordinates_at_index(&self, index: usize) -> (usize, usize) {
        let y = index.div(self.width);
        let x = index % self.width;

        (x, y)
    }
}
