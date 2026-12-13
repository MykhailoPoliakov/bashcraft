use super::item::Item;
use super::cords::{Pos3, Vec3};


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
    pub fn generate(seed: i32) -> Self {
        Self {
            blocks: [[[Block::Dirt; 8]; 8]; 64],
            layout: Vec::new(),
        }

    }

    pub fn update() {

    }

}


#[derive(Clone)]
pub struct World {
    chunks: [[Chunk; 64]; 64],
    ticks: i32,    
}

impl World {
    fn new() -> Self {
        World {
            chunks: [[Chunk::generate(67); 64]; 64],
            ticks: 0,
        }
    }
    fn load() {}
    fn save() {}
}