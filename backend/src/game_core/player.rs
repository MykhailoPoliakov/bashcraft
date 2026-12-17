use super::item::{ItemType, ItemSlot };
use super::cords::{Pos3, Vec3};


enum MoveKeys {
    W = 1,
    A = 2,
    S = 3,
    D = 4,
}



#[derive(Copy, Clone)]
pub struct PlayerItems {
    pub inventory: [Option<ItemSlot>; 12],
    pub hot_bar: [Option<ItemSlot>; 4],
    pub hand_index: u8,
}

impl PlayerItems {
    pub fn new() -> Self {
        Self {
            inventory: [None; 12],
            hot_bar: [None; 4],
            hand_index: 0,
        }

    }
}


#[derive(Clone)]
pub struct Player {
    pub id: String,
    pub pos: Pos3,
    pub velocity: Vec3,
    pub shift_on: bool,
    pub view_angle: (f32, f32),
    pub items: PlayerItems,
    pub health: u8,
}

impl Player {
    pub fn new(id: &str, pos: Pos3) -> Self {
        Self {
            id: id.to_string(),
            pos,
            velocity: Vec3::zero(),
            shift_on: false,
            view_angle: (0.0, 180.0),
            items: PlayerItems::new(),
            health: 10,
        }
    }

    pub fn mv(keys: [bool; 5]) {
        
    }

    pub fn ch_view_angle() {
        
    }


}