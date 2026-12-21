use backend::render::framebuffer::{Framebuffer, Color};
use backend::render::presenter::present;
use std::io::Write; 

fn main() {
    let mut fb: Framebuffer = Framebuffer::new(80,40);
    //      r = x * 255 / width,  g = y * 255 / height,  b = 128
    for x in 0..fb.width{
        for y in 0..fb.height{
            let color: Color = Color::new((x*255/fb.width) as u8, (y * 255 / fb.height) as u8, 128);
            fb.set_pixel(x,y,color);
        }
    }

    for x in 25..fb.width-25{
        for y in 31..fb.height{
            fb.set_pixel(x,y,Color {r: 87,g: 88,b: 87});
        }
    }
    
    print!("\x1b[2J");
    print!("{}", present(&fb));
    std::io::stdout().flush().unwrap();
}