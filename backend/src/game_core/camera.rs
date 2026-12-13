

#[derive(Copy, Clone)]
pub struct Camera {
    pub x: f32,
    pub y: f32
}

impl Camera {
    pub fn new() -> Self {
        Self {
            x: 180.0,
            y:   0.0,
        }
    }


    pub fn render(visible_chunks: Vec<(usize,usize)>) -> String {




        "bob".to_string()
    }
}