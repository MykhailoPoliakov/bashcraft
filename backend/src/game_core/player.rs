use super::item::Item;
use super::cords::{Pos3, Vec3};
use super::camera::Camera;


enum MoveKeys {
    Shift = 0,
    W     = 1,
    A     = 2,
    S     = 3,
    D     = 4,
}



#[derive(Copy, Clone)]
pub struct PlayerItems {
    pub inventory: [Option<Item>; 12],
    pub hot_bar: [Option<Item>; 4],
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
    pub cam_view: Camera,
    pub items: PlayerItems,
    pub health: u8,

    active_chunks: Vec<(usize, usize)>,
}

impl Player {
    pub fn new(id: &str, pos: Pos3) -> Self {
        Self {
            id: id.to_string(),
            pos,
            velocity: Vec3::zero(),
            shift_on: false,
            cam_view: Camera::new(),
            items: PlayerItems::new(),
            health: 10,
            active_chunks: Vec::new(),
        }
    }

    pub fn mv(keys: [bool; 5]) {
        
    }

    pub fn get_view() {

    }
}