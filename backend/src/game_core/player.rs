use super::item::Item;
use super::cords::{Pos3, Vec3};


enum MoveKeys {
    Shift = 0,
    W     = 1,
    A     = 2,
    S     = 3,
    D     = 4,
}

pub struct Camera {
    pub x: f32,
    pub y: f32
}


pub struct PlayerItems {
    pub inventory: [Option<Item>; 12],
    pub hot_bar: [Option<Item>; 4],
    pub hand_index: u8,
}


pub struct Player {
    pub id: u32,
    pub pos: Pos3,
    pub velocity: Vec3,
    pub cam_view: Camera,
    pub items: PlayerItems,
    pub health: u8,
    pub is_online: bool,
}

impl Player {
    pub fn mv(keys: [bool; 5]) {
        
    }
}