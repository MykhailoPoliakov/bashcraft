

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
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { 
            x, 
            y, 
            z 
        }
    }

    pub const fn zero() -> Self {
        Self::new(0.0, 0.0, 0.0)
    }

    pub fn add(&mut self, other: &mut Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y, self.z + other.z)
    }

    pub fn subtract(&mut self, other: &mut Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y, self.z - other.z)
    }

    pub fn scale(&mut self, factor: f32) -> Self {
        Self::new(self.x * factor, self.y * factor, self.z * factor)
    }

    pub fn dot(&mut self, other: &Self) -> f32 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    pub fn cross(&mut self, other: &Self) -> Self {
        Self::new(
            self.y * other.z - self.z * other.y,
            self.z * other.x - self.x * other.z,
            self.x * other.y - self.y * other.x,
        )
    }

}



#[derive(Copy, Clone)]
pub struct Pos3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Pos3 {
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { 
            x, 
            y, 
            z 
        }
    }

    pub fn to_chcord3(&self) -> ChCord3 {
        ChCord3 {
            x: (self.x / 8.0) as usize,
            y: (self.y / 8.0) as usize,
        }
    }
}



#[derive(Copy, Clone)]
pub struct Cord3 {
    pub x: i8,
    pub y: i8,
    pub z: i8,
}

impl Cord3 {
    pub const fn new(x: i8, y: i8, z: i8) -> Self {
        Self { 
            x, 
            y, 
            z 
        }
    }
}



#[derive(Copy, Clone)]
pub struct ChCord3 {
    pub x: usize,
    pub y: usize,
}

impl ChCord3 {
    pub const fn new(x: usize, y: usize) -> Self {
        Self { 
            x, 
            y, 
        }
    }

    pub fn get_neighbors(&self, dist: i8) -> Vec<Self> {
        let mut neighbors_cord: Vec<Self> = Vec::from([*self]);

        for i in -dist..dist {
            for j in -dist..dist {
                if i == 0 && j == 0 { continue; }
                if self.x as i8 - i < 0 || self.y as i8 - j < 0 {continue;}
                neighbors_cord.push(Self::new(self.x - i as usize, self.y - j as usize));
            }
        }

        neighbors_cord
    } 
}

