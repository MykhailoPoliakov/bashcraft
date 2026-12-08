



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



pub struct Chunk {
    blocks: [[[Block; 8]; 8]; 64],
    entities_id: Vec<i32>,
    players_id: Vec<i32>,
}

impl Chunk {
    fn new() -> Self {
        // TODO
    }
}


pub struct World {
    chunks: [[Chunk; 64]; 64],
    ticks: i32,    
}

impl World {
    fn new() -> Self {
        World {
            chunks: [[Chunk::new(); 64]; 64],
            ticks: 0,
        }
    }
    fn load() {}
    fn save() {}
}