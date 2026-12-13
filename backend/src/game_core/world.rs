use super::item::Item;
use super::cords::{Pos3, Vec3};
use super::chunk::{Chunk};




#[derive(Clone)]
pub struct World {
    chunks: [[Chunk; 64]; 64],
    ticks: i32,    
}

impl World {
    pub fn new() -> Self {
        let chunks = std::array::from_fn(|_| {
            std::array::from_fn(|_| Chunk::generate(67))
        });

        World {
            chunks,
            ticks: 0,
        }
    }
}