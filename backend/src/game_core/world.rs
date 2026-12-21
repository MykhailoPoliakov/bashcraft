use super::cords::{Cord3};
use super::chunk::{Chunk};
use super::item::{ItemSlot};
use super::layout::{Layout};


pub struct ChestItems {
    pub capacity: [Option<ItemSlot>; 12],
    pub global_cords: (Cord3, Cord3)
}


#[derive(Clone)]
pub struct World {
    chunks: [[Chunk; 64]; 64],
    layout: Option<Layout>
}

impl World {
    pub fn new() -> Self {
        let chunks = std::array::from_fn(|_| {
            std::array::from_fn(|_| Chunk::generate(67))
        });


        World {
            chunks,
            layout: None,
        }
    }

    pub fn generate_layout(&mut self) {

    }



    pub fn add_block(&mut self, block_id: u8, world_cord: Cord3) {
        
    }

    pub fn del_block(&mut self, world_cord: Cord3) {

    }

}