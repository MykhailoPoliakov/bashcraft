use backend::render::framebuffer::{Framebuffer, Color};
use backend::render::presenter::present;
use backend::render::raster::{Point2, draw_point, fill_side, fill_triangle};
use std::io::Write; 

fn main() {
    let mut fb: Framebuffer = Framebuffer::new(100,60);

    let a: Point2 = Point2{ x: 0.2 * fb.width as f32, y: 0.2 * fb.height as f32};
    let b: Point2 = Point2{ x: 0.8 * fb.width as f32, y: 0.2 * fb.height as f32};
    let c: Point2 = Point2{ x: 0.8 * fb.width as f32, y: 0.8 * fb.height as f32};
    let d: Point2 = Point2{ x: 0.2 * fb.width as f32, y: 0.8 * fb.height as f32};
    
    

    

     
    // fill_triangle(a, b, c,&mut fb, Color{r: 0, g: 100, b: 255});
    // fill_triangle(b, c, d,&mut fb, Color{r: 0, g: 255, b: 100});

    fill_side(a, b, c, d, &mut fb, Color{r: 0, g: 255, b: 100}, Color{r: 0, g: 100, b: 255});
    
    draw_point(&mut fb, a, Color{r: 255, g: 100, b: 200});
    draw_point(&mut fb, b, Color{r: 255, g: 100, b: 200});
    draw_point(&mut fb, c, Color{r: 255, g: 100, b: 200});   
    draw_point(&mut fb, d, Color{r: 255, g: 100, b: 200}); 

    let mut out = present(&fb);
    
    print!("\x1b[2J");
    print!("{}", out);
    std::io::stdout().flush().unwrap();
}