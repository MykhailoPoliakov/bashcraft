use crate::game_core::cords::{Pos3, ChCord3};
use crate::game_core::player::Player;
use crate::game_core::layout::Layout;
use crate::render::raster::fill_side;
use super::framebuffer::{Framebuffer, Color};
use super::obj_reader::Mesh;
use super::math::{Mat4, Ver4};
use super::raster::{Point2, draw_point, draw_outline, Ver3};
use super::presenter::{present};
use std::io::Write;
//----------------------
//              DEMO RUNTIME LOOP PART "uses"
use std::thread::sleep; 
use std::time::Duration;
use std::time::Instant;
//----------------------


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
        let chunk_cords: Vec<ChCord3> = player.pos.to_chcord3().get_neighbors(2);
        for chunk_cord in chunk_cords {
            for &plane in &layout.layouts[chunk_cord.x][chunk_cord.y] {
                
            }
        }

    }

    pub fn render(&mut self) {
        let mut fb = Framebuffer::new(160, 90);

            let model = Mat4::translate(-0.5, -0.5, -0.5)
                .mul(&Mat4::rotate_y(0.6))  
                .mul(&Mat4::rotate_x(-0.3))
                .mul(&Mat4::translate(0.0, 0.0, 5.0));
            let proj = Mat4::projection(75f32.to_radians(), fb.width, fb.height, 0.1, 100.0);
            let full = model.mul(&proj);
//--------------------------------------------------------
//              DEMO RUNTIME LOOP PART
        let frame_time = Duration::from_millis(33);      

        for runtime in 0..30*60{
            let start = Instant::now();

            fb.clear(Color::new(0, 0, 0));

            let angle = runtime as f32 * -0.03;

            let model = Mat4::translate(-1.0, 0.0, -0.5)
                .mul(&Mat4::rotate_y(angle))             // spin
                .mul(&Mat4::rotate_x(-0.3))              // tilt
                .mul(&Mat4::translate(0.0, 0.0, 5.0));
            let full = model.mul(&proj);
//--------------------------------------------------------

            
            for f in &self.mesh.faces {
                let v1 = self.mesh.vertices[f[0]];
                let v2 = self.mesh.vertices[f[1]];
                let v3 = self.mesh.vertices[f[2]];
                let v4 = self.mesh.vertices[f[3]];
                if let Some(p1) = project(full.apply(v1)) 
                    && let Some(p2) = project(full.apply(v2)) 
                    && let Some(p3) = project(full.apply(v3)) 
                    && let Some(p4) = project(full.apply(v4)) {
                        let a = to_screen(p1, fb.width, fb.height);
                        let b = to_screen(p2, fb.width, fb.height);
                        let c = to_screen(p3, fb.width, fb.height);
                        let d = to_screen(p4, fb.width, fb.height);
                        fill_side(a, b, c, d, &mut fb, Color::new(0, 255, 100));
                    }

                for i in 0..4 {
                    let v1 = self.mesh.vertices[f[i]];
                    let v2 = self.mesh.vertices[f[(i + 1) % 4]];
                    
                    if let Some(p1) = project(full.apply(v1)) && let Some(p2) = project(full.apply(v2)) {
                        let a = to_screen(p1, fb.width, fb.height);
                        let b = to_screen(p2, fb.width, fb.height);
                        draw_outline(a, b, &mut fb,  Color::new(0, 164, 222));
                    }   
                }
            }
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
// -------------------------------------
//              DEMO RUNTIME LOOP PART
            sleep(frame_time.saturating_sub(start.elapsed()));
        }
//--------------------------------------
    }

}