
use crate::render::framebuffer::{Framebuffer,Color};



#[derive (Copy, Clone)]
pub struct Point2 {
    pub x: f32,
    pub y: f32,
}

impl Point2 {
    pub fn new(x: f32, y: f32) -> Self {
        Self { 
            x, 
            y, 
        }
    }
}

#[derive(Copy, Clone, Debug)]
pub struct Ver3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Ver3 {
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

pub fn draw_point(fb: &mut Framebuffer, p: Point2, color: Color) {
    if p.x < 0.0 || p.y < 0.0 || p.x >= fb.width as f32|| p.y >= fb.height as f32 { return; }
    fb.set_pixel(p.x as usize, p.y as usize, color);
}

fn edge_side(a:Point2, b: Point2, p: Point2) -> f32 {
    let ap: Point2 = Point2::new(p.x - a.x, p.y - a.y);
    let ab_perp: Point2 = Point2::new( b.y - a.y, -(b.x - a.x) );  // vec.y, -vec.x

    let dot = ap.x * ab_perp.x + ap.y * ab_perp.y;

    return dot
}

fn point_in_triangle(a: Point2, b: Point2, c: Point2, p: Point2) -> bool{
    let ab: f32 = edge_side(a, b, p);
    let bc: f32 = edge_side(b, c, p);
    let ca: f32 = edge_side(c, a, p);

    return ab >= 0.0 && bc >=0.0 && ca >=0.0 || ab <= 0.0 && bc <=0.0 && ca <=0.0 
}

fn max_f32(a: f32, b: f32) -> f32{
    if a > b { return a; }
    else { return b; }
}
fn min_f32(a: f32, b: f32) -> f32{
    if a < b { return a; }
    else { return b; }
}

pub fn fill_triangle(a: Point2, b: Point2, c: Point2, fb: &mut Framebuffer, color: Color){
    
     let min_x: f32 = max_f32(min_f32(min_f32(a.x, b.x),c.x), 0.0);
     let min_y: f32 = max_f32(min_f32(min_f32(a.y, b.y), c.y), 0.0);
     let max_x: f32 = min_f32(max_f32(max_f32(a.x, b.x),c.x), fb.width as f32);
     let max_y: f32 = min_f32(max_f32(max_f32(a.y, b.y), c.y), fb.height as f32);

    for x_i in min_x as usize..max_x as usize +1{
        for y_i in min_y as usize..max_y as usize +1{
            let p: Point2 = Point2 { x: x_i as f32, y: y_i as f32};
            if !point_in_triangle(a, b, c, p) { continue;}
            fb.set_pixel(x_i as usize, y_i as usize, color);
        }
    }
}

pub fn fill_side(a: Point2, b: Point2, c: Point2, d: Point2, fb: &mut Framebuffer, color1: Color, color2: Color) {
    fill_triangle(a, b, c, fb, color1);
    fill_triangle(a, c, d, fb, color2);
}


fn point_on_outline(a: Point2, b: Point2, p: Point2) -> bool {
    let dx: f32 = b.x - a.x;
    let dy: f32 = b.y - a.y;
    let length: f32 = (dx * dx + dy * dy).sqrt();

    return edge_side(a, b, p).abs() <= 0.5 * length
}

pub fn draw_outline(a: Point2, b: Point2, fb: &mut Framebuffer, color: Color){
    let min_x: f32 = max_f32(min_f32(a.x, b.x), 0.0);
    let min_y: f32 = max_f32(min_f32(a.y, b.y), 0.0);
    let max_x: f32 = min_f32(max_f32(a.x, b.x), fb.width as f32);
    let max_y: f32 = min_f32(max_f32(a.y, b.y), fb.height as f32);

    if max_x < 0.0 || max_y < 0.0 { return; }

    for x_i in min_x as usize..max_x as usize +1{
        for y_i in min_y as usize..max_y as usize +1{
            let p: Point2 = Point2 { x: x_i as f32 + 0.5, y: y_i as f32 + 0.5};
            if !point_on_outline(a, b, p) { continue;}
            fb.set_pixel(x_i, y_i, color);
        }
    }
}
