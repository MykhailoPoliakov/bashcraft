use super::framebuffer::Framebuffer;
use std::io::Write; 

pub fn present(fb: &Framebuffer) -> String {
    let mut out = String::new();
    out.push_str("\x1b[H");

    
    for y in (0..fb.height).step_by(2){
        for x in 0..fb.width{
                // foreground
                let top = fb.get_pixel(x, y);
                out.push_str(&format!("\x1b[38;2;{};{};{}m", top.r, top.g, top.b));
                // background
                let bottom = fb.get_pixel(x, y + 1);
                out.push_str(&format!("\x1b[48;2;{};{};{}m", bottom.r, bottom.g, bottom.b));
                // char
                out.push('▀');
        }
        // \n
        out.push_str(&format!("\x1b[0m")); 
        out.push('\n');
    }
    return out
}