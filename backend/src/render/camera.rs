use crate::game_core::player::Player;
use crate::game_core::layout::Layout;
use super::framebuffer::{Framebuffer, Color};
use super::obj_reader::Mesh;
use super::math::{Mat4, Ver4};
use super::raster::{Point2, draw_point, Ver3};
use super::presenter::{present};
use std::io::Write; 


// 8 divide by w.
pub fn project(p: Ver4) -> Option<Point2> {
    if p.w < 0.1 { return None; }
    Some(Point2::new(p.x / p.w, p.y / p.w))
}

// 8 the screen matrix
pub fn to_screen(p: Point2, width: usize, height: usize) -> Point2 {
    let x = (p.x + 1.0) / 2.0 * width as f32;
    let y = (1.0 - p.y) / 2.0 * height as f32;
    Point2::new(x, y)
}


#[derive(Clone)]
pub struct Camera {
    mesh: Mesh,
    fb: Framebuffer,
}

impl Camera {
    pub fn new() -> Self {
        
        Camera {
            mesh: Mesh {
                vertices: Vec::from([
                    Ver3::new(1.0,0.0,1.0), 
                    Ver3::new(0.0,0.0,1.0),
                    Ver3::new(0.0,0.0,0.0),
                    Ver3::new(1.0,0.0,0.0),

                    Ver3::new(2.0,0.0,1.0), 
                    Ver3::new(1.0,0.0,1.0),
                    Ver3::new(1.0,0.0,0.0),
                    Ver3::new(2.0,0.0,0.0)
                ]),
                faces: vec![[0,1,2,3], [4,5,6,7]],
                texture_id: Vec::new(),
            },
            fb: Framebuffer::new(80, 40),
        }
    }


    pub fn create_mesh(&mut self, player: &Player, layout: &Layout) {




    }

    pub fn render(&mut self) {

        let mut fb = Framebuffer::new(80, 40);

        let model = Mat4::translate(-0.5, -0.5, -0.5)        // 1. centre the cube
            .mul(&Mat4::rotate_y(0.6))  
            .mul(&Mat4::rotate_x(-0.3))                        // 2. rotate
            .mul(&Mat4::translate(0.0, 0.0, 4.0));           // push it forward
        let proj = Mat4::projection(70f32.to_radians(), fb.width, fb.height, 0.1, 100.0);
        let full = model.mul(&proj);

        for v in &self.mesh.vertices {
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
}