use super::cords::{Pos3, Vec3};
use super::chunk::{Chunk};


// to compile the backend folder, without errrors:
use crate::game_core::cords::Cord3;
use crate::game_core::item::ItemSlot;

pub struct ChestItems {
    pub capacity: [Option<ItemSlot>; 12],
    pub global_cords: (Cord3, Cord3)
}


#[derive(Clone)]
pub struct World {
    chunks: [[Chunk; 64]; 64],  
}

impl World {
    pub fn new() -> Self {
        let chunks = std::array::from_fn(|_| {
            std::array::from_fn(|_| Chunk::generate(67))
        });

        World {
            chunks,
        }
    }
}