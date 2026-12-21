use super::cords::{Pos3, Dir3};





#[derive(Copy, Clone)]
pub struct Plane {
    pos: Pos3,
    dir: Dir3,
    block_type: u8,
}



#[derive(Clone)]
pub struct Layout {
    layouts: [[Vec<Plane>; 64]; 64]
}