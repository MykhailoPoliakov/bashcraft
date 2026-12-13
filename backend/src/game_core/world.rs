use super::item::Item;
use super::cords::{Pos3, Vec3};


pub enum Dir3 {
    Up,
    Down,
    Left,
    Right,
    Front,
    Back,
}


pub enum Block {
    Grass,
    Dirt,
    Stone,
    Wood,
    Iron,
    Diamond,
    Chest([Option<Item>;12]),
    CraftingTable,
}


pub struct Plane {
    pos: Pos3,
    dir: Dir3,
    block_type: u8,
}


pub struct Chunk {
    blocks: [[[Block; 8]; 8]; 64],
    entities_id: Vec<i32>,
    players_id: Vec<i32>,
    layout: Vec<Plane>,
}

impl Chunk {
    pub fn generate() {

    }

    pub fn update() {

    }

}


pub struct World {
    chunks: [[Chunk; 64]; 64],
    ticks: i32,    
}

impl World {
    fn new() -> Self {
        World {
            chunks: [[Chunk::generate(); 64]; 64],
            ticks: 0,
        }
    }
    fn load() {}
    fn save() {}
}