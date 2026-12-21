

#[derive (Copy, Clone)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Color {
    pub fn new(r: u8, g: u8, b: u8) -> Self {
        Self { 
            r, 
            g, 
            b 
        }
    }
}


#[derive(Clone)]
pub struct Framebuffer {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<Color>,
}

impl Framebuffer {
    pub fn new (width: usize, height: usize) -> Self{
        Self { 
            width, 
            height,
            pixels: vec![Color { r: 0, g: 0, b: 0 }; width * height]
        }
    }
    pub fn clear(&mut self, color: Color) {
        self.pixels.fill(color);
    }

    pub fn set_pixel(&mut self, x: usize, y: usize, color: Color){
        if x >= self.width || y >= self.height { return; }
        let index = y * self.width + x;
        self.pixels[index] = color;
    }

    pub fn get_pixel(&self, x: usize, y: usize) -> Color {
        if x >= self.width || y >= self.height { return Color { r: 0, g: 0, b: 0 };}
        let index = y * self.width + x;
        return self.pixels[index];
    }
}

