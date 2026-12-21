use super::item::{BlockType};
use super::cords::{Pos3, Vec3, Cord3};




#[derive(Clone)]
pub struct Chunk {
    blocks: [[[BlockType; 8]; 8]; 64],
}

impl Chunk {

    //TODO
    pub fn generate(seed: i32) -> Self {

        // generate blocks
        let blocks = [[[BlockType::Air; 8]; 8]; 64];

        let chunk = Self {
            blocks,
        };

        chunk

    }

    fn generate_layout(&mut self) {
        for chunk_slice in &self.blocks {
            for block_line in chunk_slice {
                for block in block_line {
                    match block {
                        BlockType::Air => {
                            
                        }
                        _ => {
                    
                        }
                    }
                }
            }
        } 
    }

}
