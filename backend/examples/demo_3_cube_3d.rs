use backend::render::framebuffer::{Framebuffer, Color};
use backend::render::presenter::present;
use backend::render::raster::draw_point;
use backend::render::obj_reader::read_obj;
use backend::render::math::{Mat4, project, to_screen};
use std::io::Write; 

fn main() {
    let mesh = read_obj("backend/assets/models/cube.obj");
    let mut fb = Framebuffer::new(80, 40);

    let model = Mat4::translate(-0.5, -0.5, -0.5)        // 1. centre the cube
    .mul(&Mat4::rotate_y(0.6))                       // 2. rotate
    .mul(&Mat4::translate(0.0, 0.0, 3.0));           // push it forward
    let proj = Mat4::projection(70f32.to_radians(), fb.width, fb.height, 0.1, 100.0);
    let full = model.mul(&proj);

    for v in &mesh.vertices {
        if let Some(p) = project(full.apply(*v)) {
           let s = to_screen(p, fb.width, fb.height);
           draw_point(&mut fb, s, Color::new(255, 255, 255));
        }
    }

    let out = present(&fb);
    
    print!("\x1b[2J");
    print!("{}", out);
    std::io::stdout().flush().unwrap();

    
}