pub mod cords;
pub mod player;
use player::Player;
pub mod chunk;
pub mod world;
use world::World;
pub mod item;
pub mod camera;



pub struct Game {
    world: World,
    players: Vec<Player>,

    rendered_chunks: Vec<(usize, usize)>, 
    active_players: Vec<u32>,

}


impl Game {
    pub fn new() -> Self {
        Self {
            world: World::new(),
            players: Vec::new(),

            rendered_chunks: Vec::new(), 
            active_players: Vec::new(),

        }
    }


    pub fn load() {

    }

    pub fn save() {

    }

    pub fn run() {
        while true {
            std::thread::sleep(std::time::Duration::from_millis(5));

        }
    }
}