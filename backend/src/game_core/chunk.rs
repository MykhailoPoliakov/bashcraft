use super::item::Item;
use super::cords::{Pos3, Vec3, Cord3};

#[derive(Copy, Clone)]
pub enum Dir3 {
    Up,
    Down,
    Left,
    Right,
    Front,
    Back,
}


#[derive(Copy, Clone)]
pub enum Block {
    Air,
    Grass,
    Dirt,
    Stone,
    Wood,
    Iron,
    Diamond,
    Chest([Option<Item>;12]),
    CraftingTable,
}


#[derive(Copy, Clone)]
pub struct Plane {
    pos: Pos3,
    dir: Dir3,
    block_type: u8,
}


#[derive(Clone)]
pub struct Chunk {
    blocks: [[[Block; 8]; 8]; 64],
    layout: Vec<Plane>,
}

impl Chunk {

    //TODO
    pub fn generate(seed: i32) -> Self {

        // generate blocks
        let blocks = [[[Block::Air; 8]; 8]; 64];


        // generate layout
        let layout: Vec<Plane> = Vec::new();

        let mut chunk = Self {
            blocks,
            layout,
        };

        chunk.add_block(1, Cord3::new(0,0,0));




        chunk

    }

    pub fn add_block(&mut self, block_ind: u8, cord: Cord3) {

    }

    pub fn del_block(&mut self, cord: Cord3) {

    }

}
