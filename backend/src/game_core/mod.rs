pub mod cords;
pub mod player;
use player::Player;
pub mod chunk;
pub mod world;
use world::World;
pub mod item;
pub mod layout;



pub struct Game {
    world: World,
    players: Vec<Player>,

    rendered_chunks: Vec<(usize, usize)>, 
    active_players: Vec<u32>,
    ticks: i32,  

}


impl Game {
    pub fn new() -> Self {
        Self {
            world: World::new(),
            players: Vec::new(),

            rendered_chunks: Vec::new(), 
            active_players: Vec::new(),
            ticks: 0,
        }
    }


    pub fn load(path: String) {

    }

    pub fn save(path: String) {

    }

    pub fn run(path: String) {
        // if path is empty create empty world there if not enter given world


        while true {





            std::thread::sleep(std::time::Duration::from_millis(5));

        }
    }
}