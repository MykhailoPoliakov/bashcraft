use super::cords::{Pos3, Dir3};





#[derive(Copy, Clone)]
pub struct Plane {
    pub pos: Pos3,
    pub dir: Dir3,
    pub block_type: u8,
}



#[derive(Clone)]
pub struct Layout {
    pub layouts: [[Vec<Plane>; 64]; 64]
}